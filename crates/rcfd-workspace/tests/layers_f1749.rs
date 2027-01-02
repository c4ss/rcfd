//! ADR 1805 (F-1749), part 1, the rows L11, W1 and W2: prism layers in a mesh that is brought, through `build_mesh`, and
//! the friction they give on the wall of a pipe.

use f1749::{half_pipe, straight, Shape, Soup};
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_mesh::surface::box_surface;
use rcfd_project::Project;
use rcfd_workspace::{RpcError, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[path = "../../rcfd-io/tests/f1749/mod.rs"]
mod f1749;

fn setup(tag: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-f1749-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, tag, "test").unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let ws = Workspace::open(&root).unwrap();
    (root, ws)
}

/// Half of a pipe of diameter 1 and length 4; the middle half of its wall is the group `middle`.
fn pipe() -> Shape {
    let wall = |_: usize, j: usize| if (8..24).contains(&j) { "middle" } else { "wall" };
    half_pipe("pipe", wall, straight)
}

fn build(ws: &Workspace, name: &str, params: Value) -> Result<Value, RpcError> {
    ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}))
}

fn stacks() -> Value {
    let one = json!({"first": 0.01, "growth": 1.2, "count": 6});
    json!({"wall": one, "middle": one})
}

/// L11: a mesh of the project gets layers, the build repeats, the answer says what became of them and of the inside.
#[test]
fn l11_the_tool_gives_a_brought_mesh_layers() {
    let (root, ws) = setup("l11");
    let pipe = pipe();
    std::fs::write(root.join("pipe.msh"), &pipe.file).unwrap();
    let r = build(&ws, "pipe", json!({"file": "pipe.msh", "layers": stacks()})).unwrap();
    println!("L11: {}", serde_json::to_string_pretty(&r).unwrap());
    let s = &r["surface"];
    assert_eq!(s["cells_brought"], pipe.mesh.n_cells());
    assert!(
        s["notes"][0].as_str().unwrap().contains("the inside was made anew"),
        "{s}"
    );
    let walls = s["layers"]["walls"].as_array().unwrap();
    assert_eq!(walls.len(), 2);
    for w in walls {
        assert_eq!(w["asked"], json!({"first": 0.01, "growth": 1.2, "count": 6}));
        assert!(
            w["area_full"].as_f64().unwrap() >= 0.99 * w["area"].as_f64().unwrap(),
            "{w}"
        );
    }
    let planes: Vec<&str> = s["layers"]["planes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["group"].as_str().unwrap())
        .collect();
    for name in ["mirror", "inlet", "outlet"] {
        assert!(planes.contains(&name), "{planes:?}");
    }
    let again = ws.build_mesh(&json!({"name": "pipe", "verify": true})).unwrap();
    println!("L11 verify: {again}");
    assert_eq!(again["equal"], true, "{again}");
    let recipe = std::fs::read_to_string(root.join("meshes/pipe.recipe.json")).unwrap();
    let recipe: Value = serde_json::from_str(&recipe).unwrap();
    let params = recipe["steps"][0]["params"].as_object().unwrap();
    assert_eq!(params.keys().collect::<Vec<_>>(), ["file", "layers"]);

    // refused, each with its place, and nothing written
    for (params, place) in [
        (json!({"file": "pipe.msh"}), "/params/layers"),
        (
            json!({"file": "pipe.msh", "layers": stacks(), "unit": "mm"}),
            "/params/unit",
        ),
        (
            json!({"file": "pipe.msh", "layers": stacks(), "size": 0.1}),
            "/params/size",
        ),
        (
            json!({"file": "pipe.msh", "layers": {"walls": stacks()["wall"]}}),
            "/params/layers",
        ),
        (
            json!({"file": "pipe.msh", "layers": {"wall": {"first": 0.01, "growth": 0.9, "count": 6}}}),
            "/params/layers/wall",
        ),
    ] {
        let e = build(&ws, "no", params).expect_err("refused");
        let d = e.data.unwrap_or(Value::Null)["diagnostics"].clone();
        println!("L11 refused: {d}");
        assert_eq!(d.as_array().map(Vec::len), Some(1), "{d}");
        assert_eq!(d[0]["path"], place);
    }
    assert!(!root.join("meshes/no.rcfdmesh").exists());
}

/// L11 for a surface file: `layers` works after the remesher, and a recipe without it is as before.
#[test]
fn l11_a_surface_file_with_and_without_layers() {
    let (root, ws) = setup("l11s");
    let all = box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]);
    let mut parts: Vec<(&str, Soup)> = vec![
        ("inlet", vec![]),
        ("outlet", vec![]),
        ("floor", vec![]),
        ("roof", vec![]),
        ("left", vec![]),
        ("right", vec![]),
    ];
    for t in (0..all.n_tris()).map(|i| all.tri_points(i)) {
        let on = |d: usize, x: f64| t.iter().all(|p| p[d] == x);
        let k = [on(0, 0.0), on(0, 2.0), on(2, 0.0), on(2, 1.0), on(1, 0.0), true]
            .iter()
            .position(|x| *x)
            .unwrap();
        parts[k].1.push(t);
    }
    let file = |one: bool| {
        let mut stl = String::new();
        for (name, tris) in &parts {
            let name = if one && ["roof", "left", "right"].contains(name) {
                "sides"
            } else {
                *name
            };
            stl += &format!("solid {name}\n");
            for t in tris {
                stl += "facet normal 0 0 0\nouter loop\n";
                for [x, y, z] in t {
                    stl += &format!("vertex {x} {y} {z}\n");
                }
                stl += "endloop\nendfacet\n";
            }
            stl += &format!("endsolid {name}\n");
        }
        stl
    };
    std::fs::write(root.join("duct.stl"), file(false)).unwrap();
    std::fs::write(root.join("one.stl"), file(true)).unwrap();
    let plain = json!({"file": "duct.stl", "unit": "m", "size": 0.25});
    let mut layered = plain.clone();
    layered["layers"] = json!({"floor": {"first": 0.02, "growth": 1.2, "count": 4}});
    let mut one = layered.clone();
    one["file"] = json!("one.stl");
    let keys = |name: &str| -> Vec<String> {
        let text = std::fs::read_to_string(root.join(format!("meshes/{name}.recipe.json"))).unwrap();
        let recipe: Value = serde_json::from_str(&text).unwrap();
        recipe["steps"][0]["params"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    };
    let r = build(&ws, "plain", plain).unwrap();
    assert!(r["surface"].get("layers").is_none(), "{r}");
    assert!(!keys("plain").contains(&"layers".to_string()));
    let r = build(&ws, "layered", layered).unwrap();
    let wall = &r["surface"]["layers"]["walls"][0];
    println!("L11 surface: {}", r["surface"]["layers"]);
    assert_eq!(wall["group"], "floor");
    assert!(
        wall["area_full"].as_f64().unwrap() >= 0.99 * wall["area"].as_f64().unwrap(),
        "{wall}"
    );
    assert!(r["surface"]["layers"].get("notes").is_none(), "{r}");
    assert!(keys("layered").contains(&"layers".to_string()));
    let again = ws.build_mesh(&json!({"name": "layered", "verify": true})).unwrap();
    assert_eq!(again["equal"], true, "{again}");
    // T2: roof, left and right as one group, which is not plane
    let e = format!("{:?}", build(&ws, "one", one.clone()).expect_err("refused"));
    println!("T2 refused: {e}");
    for part in ["'floor'", "'sides'", "a group of its own", "incomplete"] {
        assert!(e.contains(part), "{part}: {e}");
    }
    one["layers"]["floor"]["incomplete"] = json!("allow");
    let r = build(&ws, "one", one).unwrap();
    let l = &r["surface"]["layers"];
    println!("T2: {l}");
    let wall = &l["walls"][0];
    assert!(
        wall["area_full"].as_f64().unwrap() < 0.9 * wall["area"].as_f64().unwrap(),
        "{wall}"
    );
    let notes = l["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 2, "{l}");
    assert!(notes[0].as_str().unwrap().starts_with("warning: "), "{l}");
    let note = notes[1].as_str().unwrap();
    assert!(
        note.contains("'sides'") && note.contains("one group for each of them"),
        "{note}"
    );
}

/// Laminar flow in the pipe, Re 100 on the diameter, the parabola at the inlet: the friction on `middle` over that of Hagen
/// and Poiseuille for the flow that leaves, and the same for the pressure loss (reported, not judged).
fn friction(root: &Path, mesh: &str, gradient: &str) -> Option<f64> {
    let text = format!(
        r#"
[mesh]
source = "file"
file = "{mesh}"
[physics]
nu = 0.01
rho = 1.0
[boundaries.inlet]
velocity = "fixed"
velocity_expression_z = "2 [m/s] * (1 - 4 [1/m^2] * (x * x + y * y))"
pressure = "zero_gradient"
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.mirror]
velocity = "symmetry"
[boundaries.wall]
velocity = "fixed"
[boundaries.middle]
velocity = "fixed"
[initial]
velocity = [0.0, 0.0, 1.0]
[solver]
algorithm = "simplec"
convection = "linear_upwind"
linear_upwind_gradient = "{gradient}"
max_iterations = 3000
tolerance_u = 1e-6
tolerance_p = 1e-6
[reports.friction]
type = "force"
patch = "middle"
component = "viscous"
direction = [0.0, 0.0, 1.0]
[reports.flow]
type = "mass_flow"
patch = "outlet"
[reports.p_in]
type = "area_average"
patch = "inlet"
field = "p"
[reports.p_out]
type = "area_average"
patch = "outlet"
field = "p"
"#
    );
    let mut case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}"));
    case.base_dir = root.to_path_buf();
    let mut sim = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    let clock = std::time::Instant::now();
    while !sim.is_done() {
        let s = sim.step();
        if sim.iteration() % 100 == 0 {
            let (i, t) = (sim.iteration(), clock.elapsed());
            println!("{mesh}: {i} iterations, {t:?}, {s:?}, {:?}", sim.report_values());
        }
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
    println!(
        "{mesh}: {} iterations, converged {}",
        sim.iteration(),
        sim.is_converged()
    );
    if !sim.is_converged() {
        return None;
    }
    let values = sim.report_values();
    let value = |name: &str| -> f64 {
        let (_, v) = values.iter().find(|(n, _)| n == name).unwrap();
        v.as_ref().unwrap().value
    };
    // half a pipe of radius 1/2: friction 8 mu Q L / R^2, pressure loss 16 mu Q L / (pi R^4)
    let q = value("flow");
    let f = value("friction") / (8.0 * 0.01 * q * 2.0 / 0.25);
    let p = (value("p_in") - value("p_out")) / (16.0 * 0.01 * q * 4.0 / (std::f64::consts::PI * 0.0625));
    println!("{mesh}: flow {q:.6}, friction {f:.5} and pressure loss {p:.5} of Hagen and Poiseuille");
    Some(f)
}

/// W3: with layers the friction is within 3 percent; W4: without them the error is at least twice as large. Both with the
/// gradient for tetrahedra (ADR 1805, amendment 10).
#[test]
fn w_layers_give_the_friction_of_a_pipe() {
    let (root, ws) = setup("w");
    std::fs::write(root.join("pipe.msh"), pipe().file).unwrap();
    build(&ws, "layered", json!({"file": "pipe.msh", "layers": stacks()})).unwrap();
    let error = |mesh: &str| {
        let f = friction(&root, mesh, "point_neighbours");
        (f.unwrap_or_else(|| panic!("{mesh}: not converged")) - 1.0).abs()
    };
    let with = error("meshes/layered.rcfdmesh");
    let without = error("pipe.msh");
    println!(
        "W3: error {with:.4}; W4: error {without:.4}, {:.1} times",
        without / with
    );
    assert!(with <= 0.03, "W3: {with}");
    assert!(without >= 2.0 * with, "W4: {without} against {with}");
}

/// W1 and W2 missed: with the usual gradient the flow with layers does not settle within 3000 iterations.
#[test]
#[ignore = "heavy record: 85 min (ADR 1805, amendment 10)"]
fn w1_w2_known_miss() {
    let (root, ws) = setup("w1");
    std::fs::write(root.join("pipe.msh"), pipe().file).unwrap();
    build(&ws, "layered", json!({"file": "pipe.msh", "layers": stacks()})).unwrap();
    let f = friction(&root, "meshes/layered.rcfdmesh", "face_neighbours");
    assert_eq!(f, None, "W1 settles now: give it and W2 their limits back");
}
