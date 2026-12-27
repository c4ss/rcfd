//! ADR 1623 (F-1497), W1 and W3: from an STL file in the project folder to a run by the tools of the MCP server alone, and
//! what `import_mesh` says to a surface.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_io::stl::{write_ascii, StlSolid};
use rcfd_mcp::policy::Policy;
use rcfd_mesh::surface::box_surface;
use serde_json::json;

/// A duct of 2 x 1 x 1 m with the regions `inlet`, `outlet` and `walls`.
fn duct() -> String {
    let s = box_surface([0.0; 3], [2.0, 1.0, 1.0], [4, 2, 2]);
    let region = |i: usize| {
        let t = s.tri_points(i);
        match () {
            _ if t.iter().all(|p| p[0] == 0.0) => "inlet",
            _ if t.iter().all(|p| p[0] == 2.0) => "outlet",
            _ => "walls",
        }
    };
    ["inlet", "outlet", "walls"]
        .map(|name| {
            let triangles: Vec<_> = (0..s.n_tris())
                .filter(|&i| region(i) == name)
                .map(|i| s.tri_points(i))
                .collect();
            write_ascii(&StlSolid {
                name: name.into(),
                stored_normals: vec![[0.0, 0.0, 1.0]; triangles.len()],
                triangles,
            })
            .unwrap()
        })
        .concat()
}

/// W1: `build_mesh`, `new_case`, `check_case_mesh`, `validate_case`; the case the tools wrote runs and keeps its mass.
#[test]
fn w1_from_an_stl_to_a_run_by_the_tools_alone() {
    let dir = project("f1497w1");
    std::fs::write(dir.join("duct.stl"), duct()).unwrap();
    let s = server(&dir, Policy::default());
    let params = json!({"file": "duct.stl", "unit": "m", "size": 0.25});
    let built = ok(&call(
        &s,
        "build_mesh",
        json!({"name": "duct", "family": "surface", "params": params}),
    ));
    println!("W1: {built}");
    let settings = json!({
        "mesh": {"source": "file", "file": built["mesh_file"]},
        "physics": {"nu": 0.1, "rho": 1.0},
        "boundaries": {
            "inlet": {"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0]},
            "outlet": {"velocity": "zero_gradient", "pressure": "fixed", "pressure_value": 0.0},
            "walls": {"velocity": "fixed"},
        },
        "solver": {"algorithm": "simplec", "convection": "upwind", "max_iterations": 400, "pressure_rel_tol": 1e-8},
    });
    let case = ok(&call(&s, "new_case", json!({"name": "duct", "settings": settings})));
    let path = case["path"].as_str().unwrap().to_string();
    let mesh = ok(&call(&s, "check_case_mesh", json!({"case": path})));
    assert_eq!(mesh["ok"], true, "{mesh}");
    let valid = ok(&call(&s, "validate_case", json!({"case": path})));
    println!("W1: {valid}");
    assert!(!valid.to_string().contains("\"severity\":\"error\""), "{valid}");

    let mut sim = Simulation::new(&Case::load(dir.join(&path)).unwrap()).unwrap();
    let steps = sim.run(400);
    assert!(sim.failure().is_none() && steps > 1, "{:?}", sim.failure());
    let m = mesh_file(&dir);
    let through = |name: &str| -> f64 {
        let p = m.patches().iter().find(|p| p.name == name).unwrap();
        sim.flux()[p.start..p.start + p.size].iter().sum()
    };
    let (inflow, outflow) = (through("inlet"), through("outlet"));
    println!("W1: {steps} steps, in {inflow}, out {outflow}");
    assert!((inflow + 1.0).abs() <= 1e-12);
    assert!((inflow + outflow).abs() <= 1e-6 * inflow.abs());
}

fn mesh_file(dir: &std::path::Path) -> rcfd_mesh::Mesh {
    let nm = rcfd_io::native_mesh::read_file(dir.join("meshes/duct.rcfdmesh")).unwrap();
    nm.mesh.unwrap()
}

/// W3: `import_mesh` of a surface names the call that makes a mesh of it.
#[test]
fn w3_import_mesh_sends_a_surface_to_build_mesh() {
    let dir = project("f1497w3");
    std::fs::write(dir.join("duct.stl"), duct()).unwrap();
    let r = call(
        &server(&dir, Policy::default()),
        "import_mesh",
        json!({"path": "duct.stl"}),
    );
    assert_eq!(err_code(&r), 1003);
    let text = r.to_string();
    println!("W3: {text}");
    for w in ["build_mesh", "surface", "file: ", "unit: ", "size: ", "duct.stl"] {
        assert!(text.contains(w), "{w}: {text}");
    }
    assert!(!dir.join("meshes/duct.stl").exists());
}
