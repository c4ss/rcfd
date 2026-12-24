//! F-1376 (ADR 1467), rows G1 and N1: the gradient in a list of cells has the bits of the gradient of the whole field, and one
//! steady iteration factorises a momentum matrix once for the components that share it, and again for one that does not.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_fv::gradient::{least_squares, least_squares_at};
use rcfd_fv::FvGeometry;
use std::path::Path;
use std::sync::Arc;

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml_in(text, &root()).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn shipped(path: &str) -> Simulation {
    build(&std::fs::read_to_string(root().join(path)).unwrap())
}

/// A duct whose lower side is a plane of symmetry: the equation of the component normal to it has another diagonal there.
const DUCT: &str = r#"
[mesh]
generator = "box_3d"
nx = 8
ny = 6
nz = 5
lx = 2.0
ly = 1.0
lz = 1.0

[physics]
nu = 0.02

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "symmetry"

[boundaries.ymax]
velocity = "fixed"

[boundaries.zmin]
velocity = "fixed"

[boundaries.zmax]
velocity = "fixed"

[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 100
"#;

fn bits(v: &Vec3) -> [u64; 3] {
    v.map(f64::to_bits)
}

#[test]
fn g1_the_gradient_in_some_cells_has_the_bits_of_the_whole_field() {
    let duct = build(DUCT);
    let mesh = &duct.geom.mesh;
    // every point moved by up to a tenth of a cell: no face is normal to the line between its centres
    let moved = mesh.points().iter().map(|x| {
        let s = |a: f64| 0.015 * (7.3 * x[0] + 5.1 * x[1] + 3.7 * x[2] + a).sin();
        [x[0] + s(0.0), x[1] + s(1.0), x[2] + s(2.0)]
    });
    let skewed = rcfd_mesh::motion::moved_mesh(mesh, moved.collect()).unwrap();
    let geoms = [
        ("skewed box", FvGeometry::new(Arc::new(skewed)).unwrap()),
        (
            "fan sector",
            (*shipped("example-projects/axial-fan/cases/fan01-passage-upwind.toml").geom).clone(),
        ),
        ("2D", (*shipped("cases/channel/kepsilon_channel.toml").geom).clone()),
    ];
    for (name, g) in &geoms {
        let f = |x: &Vec3| (3.1 * x[0]).sin() + x[1] * (2.3 * x[2]).cos() + 0.3 * x[1] * x[1];
        let cells: Vec<f64> = g.mesh.cell_centres().iter().map(f).collect();
        let bvals: Vec<f64> = g.mesh.face_centres()[g.n_internal..].iter().map(f).collect();
        let whole = least_squares(g, &cells, &bvals);
        let all: Vec<usize> = (0..g.n_cells()).collect();
        // any order, one cell twice
        let some = [g.n_cells() - 1, 0, g.n_cells() / 2, 0];
        for at in [&all[..], &some[..]] {
            let got = least_squares_at(g, &cells, &bvals, at);
            let other = at.iter().zip(&got).filter(|(&c, v)| bits(v) != bits(&whole[c])).count();
            assert_eq!((got.len(), other), (at.len(), 0), "{name}: cells with other bits");
        }
        println!("{name}: {} cells", all.len());
    }
}

#[test]
fn n1_a_momentum_matrix_is_factorised_once_for_the_components_that_share_it() {
    let builds = |mut sim: Simulation| -> Vec<usize> {
        (0..6)
            .map(|_| {
                let before = sim.simple_solver().unwrap().momentum_builds;
                sim.step();
                sim.simple_solver().unwrap().momentum_builds - before
            })
            .collect()
    };
    let fan = builds(shipped("example-projects/axial-fan/cases/fan01-passage-upwind.toml"));
    let duct = builds(build(DUCT));
    println!("builds an iteration: fan {fan:?}, duct with a symmetry plane {duct:?}");
    assert_eq!(fan, [1; 6]);
    // x, y (another matrix), z: the last matrix alone is kept
    assert!(duct[1..].iter().all(|&b| (2..=3).contains(&b)), "{duct:?}");
}
