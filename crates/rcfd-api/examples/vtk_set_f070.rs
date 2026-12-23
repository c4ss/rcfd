//! F-070 (ADR 1336): the VTK files that `scripts/check_paraview_f070.py` opens in ParaView, and `expected.json` with the values held in
//! memory. Usage: `cargo run --release -p rcfd-api --example vtk_set_f070 -- <folder>`.

use rcfd_api::case::Case;
use rcfd_api::postproc::{wall_arrays, write_wall_files};
use rcfd_api::sim::Simulation;
use rcfd_io::vtk::{legacy_vtk_string, pvtu_string, write_vtu, PvdSeries, VtkField, VtkValues};
use rcfd_mesh::Mesh;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const CASE: &str = r#"
[mesh]
generator = "channel_2d"
nx = 24
ny = 12
lx = 2.0
ly = 0.5
[physics]
nu = 0.01
rho = 1.2
[boundaries.inlet]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 60
tolerance_u = 1e-14
tolerance_p = 1e-14
[postprocessing]
derived = ["wall_shear", "wall_y_plus"]
wall_patches = ["walls"]
"#;

/// What ParaView must show of a volume file.
fn volume(mesh: &Mesh, arrays: Value) -> Value {
    json!({"cells": mesh.n_cells(), "points": mesh.points(), "sizes": mesh.cell_volumes(), "arrays": arrays})
}

/// The arrays of `export_vtu` for a laminar steady run.
fn flow(sim: &Simulation) -> Value {
    let mesh = &sim.geom.mesh;
    volume(
        mesh,
        json!({"U": sim.velocity().values, "p": sim.field("p").unwrap(), "speed": sim.field("speed").unwrap()}),
    )
}

/// A scalar and a vector made of the cell centres, with no short decimal form.
fn made(mesh: &Mesh) -> (Vec<f64>, Vec<[f64; 3]>) {
    let c = mesh.cell_centres();
    (
        c.iter()
            .map(|x| (7.0 * x[0] - x[1]).sin() / 3.0 + 1e-9 * x[2])
            .collect(),
        c.iter().map(|x| [x[1] / 3.0, -x[2] * 1e12, x[0].exp()]).collect(),
    )
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("the output folder"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut out = serde_json::Map::new();

    let mut sim = Simulation::new(&Case::parse_toml(CASE).unwrap()).unwrap();
    let (mut pvd, mut steps) = (PvdSeries::new(), Vec::new());
    let mut done = 0;
    for (k, (n, t)) in [(5, 0.5), (20, 2.0), (60, 6.0)].into_iter().enumerate() {
        sim.run(n - done);
        done = n;
        sim.export_vtu(&dir, &format!("series_{k}")).unwrap();
        pvd.add(t, &format!("series_{k}.vtu"));
        steps.push(json!({"time": t, "data": flow(&sim)}));
    }
    pvd.write(dir.join("series.pvd")).unwrap();
    out.insert("series.pvd".into(), json!({ "steps": steps }));
    sim.export_vtu(&dir, "flow").unwrap();
    out.insert("flow.vtu".into(), flow(&sim));

    let mesh = &sim.geom.mesh;
    let (u, p) = (&sim.velocity().values, sim.field("p").unwrap());
    let fields = [
        VtkField {
            name: "U",
            values: VtkValues::Vector(u),
        },
        VtkField {
            name: "p",
            values: VtkValues::Scalar(&p),
        },
    ];
    std::fs::write(dir.join("flow.vtk"), legacy_vtk_string(mesh, &fields).unwrap()).unwrap();
    out.insert("flow.vtk".into(), volume(mesh, json!({"U": u, "p": p})));

    write_wall_files(&sim, &dir).unwrap();
    let (tau, yp) = wall_arrays(&sim, "walls").unwrap();
    let walls = mesh.patch("walls").unwrap();
    let mut ids: Vec<usize> = walls.faces().flat_map(|f| mesh.face_points(f).to_vec()).collect();
    ids.sort_unstable();
    ids.dedup();
    out.insert(
        "wall_walls.vtp".into(),
        json!({"cells": walls.size, "points": ids.iter().map(|&i| mesh.points()[i]).collect::<Vec<_>>(),
            "sizes": walls.faces().map(|f| mesh.face_area(f)).collect::<Vec<_>>(),
            "arrays": {"wall_shear": tau, "wall_y_plus": yp}}),
    );

    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
    for kind in ["tet", "prism"] {
        let mesh = rcfd_io::read_msh_file(data.join(format!("{kind}_v4.1_ascii.msh"))).unwrap();
        let (s, v) = made(&mesh);
        let fields = [
            VtkField {
                name: "s",
                values: VtkValues::Scalar(&s),
            },
            VtkField {
                name: "v",
                values: VtkValues::Vector(&v),
            },
        ];
        write_vtu(dir.join(format!("{kind}.vtu")), &mesh, &fields).unwrap();
        out.insert(format!("{kind}.vtu"), volume(&mesh, json!({"s": s, "v": v})));
        if kind == "tet" {
            std::fs::write(dir.join("tet.vtk"), legacy_vtk_string(&mesh, &fields).unwrap()).unwrap();
            out.insert("tet.vtk".into(), volume(&mesh, json!({"s": s, "v": v})));
        }
    }
    let arrays = [("s".to_string(), 1), ("v".to_string(), 3)];
    let pieces = ["tet.vtu".to_string(), "prism.vtu".to_string()];
    std::fs::write(dir.join("parts.pvtu"), pvtu_string(&pieces, &arrays)).unwrap();
    out.insert("parts.pvtu".into(), json!({ "pieces": pieces }));
    std::fs::write(dir.join("expected.json"), serde_json::to_string(&out).unwrap()).unwrap();
    println!(
        "{} files described in {}",
        out.len(),
        dir.join("expected.json").display()
    );
}
