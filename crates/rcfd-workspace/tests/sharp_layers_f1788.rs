//! ADR 1844 (F-1788): wall layers at sharp edges and corners, through `build_mesh`: the full count from 30 to 330 degrees of
//! opening, a thin first cell everywhere, and a refusal that names every place without layers.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::native_mesh;
use rcfd_mesh::quality::{check_mesh, compute_metrics};
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

type Vec3 = [f64; 3];

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(a: Vec3, x: f64) -> Vec3 {
    a.map(|y| x * y)
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

const FIRST: f64 = 0.004;
const COUNT: usize = 6;
/// Length of the sides of a fold.
const SIDE: f64 = 0.35;

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1788-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Triangles by group.
struct Soup(Vec<(&'static str, Vec<[Vec3; 3]>)>);

impl Soup {
    fn new(groups: &[&'static str]) -> Soup {
        Soup(groups.iter().map(|g| (*g, Vec::new())).collect())
    }

    /// A triangle of `group` whose normal points to the side of `out`.
    fn tri(&mut self, group: &str, [a, b, c]: [Vec3; 3], out: Vec3) {
        let n = cross(sub(b, a), sub(c, a));
        if norm(n) < 1e-12 {
            return;
        }
        let t = if dot(n, out) > 0.0 { [a, b, c] } else { [a, c, b] };
        self.0.iter_mut().find(|g| g.0 == group).unwrap().1.push(t);
    }

    fn quad(&mut self, group: &str, [a, b, c, d]: [Vec3; 4], out: Vec3) {
        self.tri(group, [a, b, c], out);
        self.tri(group, [a, c, d], out);
    }

    fn stl(&self) -> String {
        let mut s = String::new();
        for (name, tris) in &self.0 {
            s += &format!("solid {name}\n");
            for t in tris {
                s += "facet normal 0 0 0\nouter loop\n";
                for [x, y, z] in t {
                    s += &format!("vertex {x:?} {y:?} {z:?}\n");
                }
                s += "endloop\nendfacet\n";
            }
            s += &format!("endsolid {name}\n");
        }
        s
    }
}

/// A duct of 2 x 1 x 1 whose floor has a fold at x = 1 with the opening `angle` on the side of the flow: a groove below 180
/// degrees, a ridge above. A short one reaches from 0.3 to 0.7 of the width and has upright ends.
fn fold(angle: f64, short: bool) -> Soup {
    let half = 0.5 * angle.to_radians();
    let (w, h) = (SIDE * half.sin(), -SIDE * half.cos());
    let mut s = Soup::new(&["inlet", "outlet", "floor", "roof", "left", "right"]);
    let xs = [0.0, 1.0 - w, 1.0, 1.0 + w, 2.0];
    let ys: &[f64] = if short { &[0.0, 0.3, 0.7, 1.0] } else { &[0.0, 1.0] };
    let fold = |j: usize| !short || j == 1;
    for (j, y) in ys.windows(2).enumerate() {
        let (a, b) = (y[0], y[1]);
        for i in 0..4 {
            let z = |i: usize| if i == 2 && fold(j) { h } else { 0.0 };
            let (p, q) = (xs[i], xs[i + 1]);
            let (zp, zq) = (z(i), z(i + 1));
            s.quad(
                "floor",
                [[p, a, zp], [q, a, zq], [q, b, zq], [p, b, zp]],
                [0.0, 0.0, -1.0],
            );
            s.quad(
                "roof",
                [[p, a, 1.0], [q, a, 1.0], [q, b, 1.0], [p, b, 1.0]],
                [0.0, 0.0, 1.0],
            );
        }
        for (x, g, out) in [(0.0, "inlet", -1.0), (2.0, "outlet", 1.0)] {
            s.quad(g, [[x, a, 0.0], [x, b, 0.0], [x, b, 1.0], [x, a, 1.0]], [out, 0.0, 0.0]);
        }
    }
    for i in 0..4 {
        let z = |i: usize| if i == 2 && !short { h } else { 0.0 };
        let (p, q) = (xs[i], xs[i + 1]);
        for (y, g, out) in [(0.0, "left", -1.0), (1.0, "right", 1.0)] {
            s.quad(
                g,
                [[p, y, z(i)], [q, y, z(i + 1)], [q, y, 1.0], [p, y, 1.0]],
                [0.0, out, 0.0],
            );
        }
    }
    if short {
        // the ends; the flow is beside a ridge and inside a groove
        let side = if h > 0.0 { 1.0 } else { -1.0 };
        for (y, out) in [(0.3, side), (0.7, -side)] {
            for x in [1.0 - w, 1.0 + w] {
                s.tri("floor", [[x, y, 0.0], [1.0, y, 0.0], [1.0, y, h]], [0.0, out, 0.0]);
            }
        }
    }
    s
}

/// A round box of radius 1 and height 1; on its floor a cylinder of radius 0.12 and on that a cone that widens to 0.3, with a
/// flat top. Its rim has the angle `body`.
fn cone(body: f64) -> Soup {
    const N: usize = 24;
    let top = 0.3 + 0.18 * body.to_radians().tan();
    let mut s = Soup::new(&["floor", "around", "side", "roof"]);
    let p = |r: f64, k: usize, z: f64| {
        let a = (k % N) as f64 * std::f64::consts::TAU / N as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    for k in 0..N {
        let a = (k as f64 + 0.5) * std::f64::consts::TAU / N as f64;
        let away = [a.cos(), a.sin(), 0.0];
        let back = [-a.cos(), -a.sin(), 0.0];
        let ring = |r: f64, z: f64, q: f64, y: f64| [p(r, k, z), p(r, k + 1, z), p(q, k + 1, y), p(q, k, y)];
        s.quad("floor", ring(0.12, 0.0, 0.5, 0.0), [0.0, 0.0, -1.0]);
        s.quad("around", ring(0.5, 0.0, 1.0, 0.0), [0.0, 0.0, -1.0]);
        s.quad("floor", ring(0.12, 0.0, 0.12, 0.3), back);
        s.quad("floor", ring(0.12, 0.3, 0.3, top), [0.0, 0.0, 1.0]);
        s.tri(
            "floor",
            [p(0.3, k, top), p(0.3, k + 1, top), [0.0, 0.0, top]],
            [0.0, 0.0, -1.0],
        );
        s.quad("side", ring(1.0, 0.0, 1.0, 1.0), away);
        s.tri(
            "roof",
            [p(1.0, k, 1.0), p(1.0, k + 1, 1.0), [0.0, 0.0, 1.0]],
            [0.0, 0.0, 1.0],
        );
    }
    s
}

fn params(file: &str) -> Value {
    json!({"file": file, "unit": "m", "size": 0.1,
        "layers": {"floor": {"first": FIRST, "growth": 1.2, "count": COUNT}}})
}

fn build(root: &Path, ws: &Workspace, name: &str, s: &Soup) -> (Mesh, Value) {
    let file = format!("{name}.stl");
    std::fs::write(root.join(&file), s.stl()).unwrap();
    let r = ws.build_mesh(&json!({"name": name, "family": "surface", "params": params(&file)}));
    let r = r.unwrap_or_else(|e| panic!("{name}: {e:?}"));
    let m = native_mesh::read_file(root.join(format!("meshes/{name}.rcfdmesh"))).unwrap();
    (m.mesh.unwrap(), r["surface"]["layers"].clone())
}

/// S1 to S4 on one shape.
fn judge(name: &str, m: &Mesh, l: &Value) -> Vec<String> {
    let w = &l["walls"][0];
    let (area, count) = (w["area"].as_f64().unwrap(), w["area_count"].as_f64().unwrap());
    let floor = m.patch("floor").unwrap();
    let cells = l["layer_cells"].as_u64().unwrap() as usize;
    let mut highest = (0.0f64, [0.0; 3]);
    for f in floor.faces() {
        let (s, c) = (m.face_area_vectors()[f], m.face_centres()[f]);
        let h = 2.0 * dot(sub(c, m.cell_centres()[m.owner()[f]]), s) / norm(s);
        if h > highest.0 {
            highest = (h, c);
        }
    }
    let q = check_mesh(m);
    let angle = compute_metrics(m).non_orthogonality.iter().copied().fold(0.0, f64::max);
    println!(
        "{name}: count on {:.4} of the floor, {} cells over {} faces, full on {:.4}, first cell at most {:.4} of that asked at \
         {:?}, steepest {angle:.1} deg, kink {}, limits {}",
        count / area,
        cells,
        floor.size,
        w["area_full"].as_f64().unwrap() / area,
        highest.0 / FIRST,
        highest.1,
        l["kink"]["most"],
        w["limits"]
    );
    // Q1: the layer cells at the sharp points, those with a neighbour on the wall that turns by 20 degrees or more
    let (vol, n_in) = (m.cell_volumes(), m.n_internal_faces());
    let mut at_edge = vec![false; m.n_cells()];
    let mut beside: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for f in floor.faces() {
        let p = m.face_points(f);
        for k in 0..p.len() {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            if let Some(g) = beside.insert((a.min(b), a.max(b)), f) {
                let (s, t) = (m.face_area_vectors()[f], m.face_area_vectors()[g]);
                if dot(s, t) < 0.94 * norm(s) * norm(t) {
                    at_edge[m.owner()[f]] = true;
                    at_edge[m.owner()[g]] = true;
                }
            }
        }
    }
    // from the wall up through the column, whose cells come one after the other
    for c in (m.n_cells() - cells)..m.n_cells() {
        if (c + cells - m.n_cells()) % COUNT != 0 && at_edge[c - 1] {
            at_edge[c] = true;
        }
    }
    let met = compute_metrics(m).non_orthogonality;
    let (mut lean, mut step) = ((0.0f64, [0.0; 3]), (1.0f64, [0.0; 3]));
    let mut all_step = 1.0f64;
    for f in 0..m.owner().len() {
        let o = m.owner()[f];
        let n = if f < n_in { m.neighbour()[f] } else { o };
        let r = (vol[o] / vol[n]).max(vol[n] / vol[o]);
        all_step = all_step.max(r);
        if at_edge[o] || at_edge[n] {
            if met[f] > lean.0 {
                lean = (met[f], m.face_centres()[f]);
            }
            if r > step.0 {
                step = (r, m.face_centres()[f]);
            }
        }
    }
    let least = |edge: bool| {
        let of = (0..m.n_cells()).filter(|&c| !edge || at_edge[c]);
        of.map(|c| vol[c]).fold(f64::INFINITY, f64::min)
    };
    println!(
        "Q1 {name}: cells at edges {}, steepest face there {:.1} deg at {:?}, least volume there {:.3e} (everywhere {:.3e}), largest \
         step in volume there {:.1} at {:?} (everywhere {all_step:.1}), largest skewness {:.2}",
        at_edge.iter().filter(|x| **x).count(),
        lean.0,
        lean.1,
        least(true),
        least(false),
        step.0,
        step.1,
        q.max_skewness
    );
    let mut bad = Vec::new();
    if (count - area).abs() > 1e-9 * area || cells != COUNT * floor.size || !l["without"].is_null() {
        bad.push(format!("S1 {name}"));
    }
    if highest.0 > 1.05 * FIRST {
        bad.push(format!("S2 {name}: {}", highest.0 / FIRST));
    }
    if !q.is_ok() || angle > 85.0 {
        bad.push(format!("S3 {name}: {angle}, {:?}", q.errors));
    }
    bad
}

fn all(tag: &str, shapes: Vec<(String, Soup)>) {
    let (root, ws) = setup(tag);
    let mut bad = Vec::new();
    for (name, s) in &shapes {
        let (m, l) = build(&root, &ws, name, s);
        bad.extend(judge(name, &m, &l));
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn s_ridges() {
    let of = |a: u32| (format!("ridge-{a}"), fold(a.into(), false));
    all("ridge", [210, 240, 270, 300, 330].map(of).into());
}

#[test]
fn s_grooves() {
    let of = |a: u32| (format!("groove-{a}"), fold(a.into(), false));
    all("groove", [30, 60, 90, 120, 150].map(of).into());
}

#[test]
fn s_corners_of_three_faces() {
    let of = |a: u32| (format!("short-{a}"), fold(a.into(), true));
    all("short", [30, 90, 270, 330].map(of).into());
}

#[test]
fn s_cone_on_a_cylinder() {
    let of = |a: u32| (format!("cone-{a}"), cone(a.into()));
    all("cone", [30, 60].map(of).into());
}

/// S6 and S7: a place without layers is refused by name, unless the group lets it through.
#[test]
fn s6_incomplete() {
    let (root, ws) = setup("stop");
    std::fs::write(root.join("sharp.stl"), fold(12.0, false).stl()).unwrap();
    let make = |p: &Value| ws.build_mesh(&json!({"name": "sharp", "family": "surface", "params": p}));
    let mut p = params("sharp.stl");
    for given in [None, Some("stop")] {
        if let Some(v) = given {
            p["layers"]["floor"]["incomplete"] = json!(v);
        }
        let e = make(&p).expect_err("refused");
        let d = e.data.unwrap_or(Value::Null)["diagnostics"].clone();
        println!("S6: {d}");
        assert_eq!(d.as_array().map(Vec::len), Some(1), "{d}");
        assert_eq!(d[0]["path"], "/params/layers");
        let m = d[0]["message"].as_str().unwrap();
        for part in [
            "'floor'",
            "too sharp",
            "points around",
            "over",
            "\"incomplete\": \"allow\"",
        ] {
            assert!(m.contains(part), "{part}: {m}");
        }
        assert!(!root.join("meshes/sharp.rcfdmesh").exists());
    }
    p["layers"]["floor"]["incomplete"] = json!("allow");
    let r = make(&p).unwrap();
    let l = &r["surface"]["layers"];
    println!("S6: {} {}", l["without"], l["notes"]);
    let without = l["without"].as_array().unwrap();
    assert_eq!(without.len(), 1, "{l}");
    assert_eq!(without[0]["groups"], json!(["floor"]));
    let at: Vec<f64> = (0..3).map(|k| without[0]["place"][k].as_f64().unwrap()).collect();
    let bottom = -SIDE * 6f64.to_radians().cos();
    for (x, y) in at.iter().zip([1.0, 0.5, bottom]) {
        assert!((x - y).abs() <= 0.1, "{at:?}");
    }
    assert!(l["notes"][0].as_str().unwrap().starts_with("warning: "), "{l}");
    let recipe = std::fs::read_to_string(root.join("meshes/sharp.recipe.json")).unwrap();
    let recipe: Value = serde_json::from_str(&recipe).unwrap();
    let kept = &recipe["steps"][0]["params"]["layers"]["value"]["floor"]["incomplete"];
    assert_eq!(kept, "allow");
    p["layers"]["floor"]["incomplete"] = json!("maybe");
    let e = make(&p).expect_err("refused");
    let d = e.data.unwrap_or(Value::Null)["diagnostics"].clone();
    assert_eq!(d[0]["path"], "/params/layers/floor", "{d}");
}

/// S5: a laminar flow over the sharpest shapes comes to rest.
#[test]
fn s5_flow_comes_to_rest() {
    let (root, ws) = setup("flow");
    let mut bad = Vec::new();
    for (name, s) in [
        ("ridge-330", fold(330.0, false)),
        ("groove-30", fold(30.0, false)),
        ("short-330", fold(330.0, true)),
    ] {
        let (m, _) = build(&root, &ws, name, &s);
        let text = format!(
            r#"
[mesh]
source = "file"
file = "meshes/{name}.rcfdmesh"
[physics]
nu = 0.01
rho = 1.0
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
pressure = "zero_gradient"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.floor]
velocity = "fixed"
[boundaries.roof]
velocity = "symmetry"
[boundaries.left]
velocity = "symmetry"
[boundaries.right]
velocity = "symmetry"
[initial]
velocity = [1.0, 0.0, 0.0]
[solver]
algorithm = "simplec"
convection = "linear_upwind"
linear_upwind_gradient = "point_neighbours"
max_iterations = 2000
tolerance_u = 1e-5
tolerance_p = 1e-5
"#
        );
        let mut case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
        case.base_dir = root.clone();
        let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
        let mut last = String::new();
        while !sim.is_done() {
            last = format!("{:?}", sim.step());
            if sim.iteration() % 100 == 0 {
                println!("{name}: {last}");
            }
            assert!(sim.failure().is_none(), "{name}: {:?}", sim.failure());
        }
        // y+ of the first centres from the speed along the wall there
        let mut most = (0.0f64, [0.0; 3]);
        for f in m.patch("floor").unwrap().faces() {
            let (a, c) = (m.face_area_vectors()[f], m.owner()[f]);
            let n = scale(a, 1.0 / norm(a));
            let y = dot(sub(m.face_centres()[f], m.cell_centres()[c]), n);
            let u = sim.velocity().values[c];
            let along = norm(sub(u, scale(n, dot(u, n))));
            let y_plus = (y * along / 0.01).sqrt();
            if y_plus > most.0 {
                most = (y_plus, m.face_centres()[f]);
            }
        }
        println!(
            "S5 {name}: {} iterations, converged {}, largest y+ {:.3} at {:?}, last {last}",
            sim.iteration(),
            sim.is_converged(),
            most.0,
            most.1
        );
        if !sim.is_converged() {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "not converged: {bad:?}");
}
