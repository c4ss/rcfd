//! F-1806, ADR 1862 amendment 1: conduction and Rosseland radiation through the walls are those of the equation, on slanted cells too.

#[path = "../../rcfd-fv/tests/tetrahedra_box/mod.rs"]
mod tetrahedra_box;

use rcfd_api::case::Case;
use rcfd_api::radiation::Radiation;
use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::energy::EnergySolver;
use rcfd_fv::{FvGeometry, ScalarField};
use std::sync::Arc;

const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
/// Conductivity near that of the radiation at 700 K.
const K: f64 = 1.0;

fn hot(x: Vec3) -> f64 {
    700.0 + 150.0 * (3.0 * x[0]).sin() + 100.0 * x[1] * x[1] - 150.0 * (4.0 * x[2] * x[1]).cos()
}

#[test]
fn h7_conduction_and_rosseland_through_all_sides_are_the_source() {
    let case = Case::parse_toml(
        "[physics]\nrho = 1.0\ncp = 1.0\n[energy]\nenabled = true\n[radiation]\nmodel = \"rosseland\"\nabsorption_coefficient = 100.0\n",
    )
    .unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(tetrahedra_box::tetrahedra(4))).unwrap());
    let mut t = ScalarField::from_fn("T", &geom, hot);
    for side in SIDES {
        let centres = geom.mesh.face_centres();
        let faces = geom.mesh.patch(side).unwrap().faces();
        let given = faces.map(|f| [hot(centres[f]), 0.0, 0.0]).collect();
        t.set_bc(&geom, side, Box::new(FixedValue(Profile::PerFace(given))))
            .unwrap();
    }
    let mut radiation = Radiation::from_case(&case, &geom, &t.values).unwrap();
    let mut en = EnergySolver::new(geom.clone(), t, K);
    let source: Vec<f64> = geom.mesh.cell_centres().iter().map(|x| 200.0 + 300.0 * x[0]).collect();
    let given: f64 = source.iter().zip(geom.mesh.cell_volumes()).map(|(s, v)| s * v).sum();
    en.source = Some(source);
    let still = vec![0.0; geom.mesh.n_faces()];
    let mut left = 1.0;
    for _ in 0..2000 {
        left = radiation.iterate_energy(&mut en, &still, None);
        if left < 1e-12 {
            break;
        }
    }
    let heats = SIDES.map(|s| {
        [
            en.solved_heat_flow_out(s, &|_| K),
            radiation.solved_wall_flow_out(s, &en),
            en.heat_flow_out(s, K),
            radiation.wall_flow_out(s, &en),
        ]
    });
    for (side, h) in SIDES.iter().zip(heats) {
        println!(
            "H7 {side}: conduction {:.6}, {:.6} today; radiation {:.6}, {:.6} today",
            h[0], h[2], h[1], h[3]
        );
    }
    let scale = given.abs() + heats.iter().map(|h| (h[0] + h[1]).abs()).sum::<f64>();
    let off = |i: usize| (heats.iter().map(|h| h[i] + h[i + 1]).sum::<f64>() - given).abs() / scale;
    println!("residual {left:.1e}, off by {:.2e}, today {:.2e}", off(0), off(2));
    assert!(off(0) <= 1e-9, "H7: {:e}", off(0));
    assert!(off(2) >= 1e-4, "H7c: {:e}", off(2));
}
