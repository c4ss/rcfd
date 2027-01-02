//! Measurement only, never for merging: today's, the solved and the exact flux through a slanted wall, for a scalar and for the heat
//! (ADR 1861 F5, ADR 1862 H5). The test fails on purpose at its end, since a run prints only what a failed test wrote.

mod tetrahedra_box;
mod wedge_layers;

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::energy::EnergySolver;
use rcfd_fv::scalar::{boundary_flux, ScalarTransport};
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_mesh::mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;

const D: f64 = 0.3;

fn even(x: Vec3) -> f64 {
    2.0 * x[0] + 5.0 * x[2]
}

/// Solves the Laplace equation.
fn sine(x: Vec3) -> f64 {
    (PI * x[0]).sin() * (PI * x[2]).sinh() / PI.sinh()
}

/// The slope of the two fields along z, averaged over the unit square whose corner lies at `x`, at the height `z`.
fn slope(even: bool, x: f64, z: f64) -> f64 {
    if even {
        5.0
    } else {
        ((PI * x).cos() - (PI * (x + 1.0)).cos()) * (PI * z).cosh() / PI.sinh()
    }
}

fn given(mesh: Mesh, sides: &[&str], value: fn(Vec3) -> f64) -> (Arc<FvGeometry>, ScalarField) {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut s = ScalarField::from_fn("s", &geom, value);
    for side in sides {
        let centres = geom.mesh.face_centres();
        let faces = geom.mesh.patch(side).unwrap().faces();
        let v = faces.map(|f| [value(centres[f]), 0.0, 0.0]).collect();
        s.set_bc(&geom, side, Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
    }
    (geom, s)
}

#[test]
fn numbers() {
    let lean = 20f64.to_radians().tan();
    let six = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
    let three = ["wall", "top", "sides"];
    let mut table =
        String::from("\nNUMBERS mesh | cells | field | wall | exact | scalar today | new | heat today | new\n");
    for (name, mesh, sides, walls, height) in [
        (
            "tetrahedra 4",
            tetrahedra_box::tetrahedra(4),
            &six[..],
            ["zmin", "zmax"],
            1.0,
        ),
        (
            "tetrahedra 8",
            tetrahedra_box::tetrahedra(8),
            &six[..],
            ["zmin", "zmax"],
            1.0,
        ),
        (
            "tetrahedra 12",
            tetrahedra_box::tetrahedra(12),
            &six[..],
            ["zmin", "zmax"],
            1.0,
        ),
        (
            "wedges 8, 20 degrees",
            wedge_layers::wedges(8, lean),
            &three[..],
            ["wall", "top"],
            0.2,
        ),
        (
            "wedges 16, 20 degrees",
            wedge_layers::wedges(16, lean),
            &three[..],
            ["wall", "top"],
            0.2,
        ),
    ] {
        for (field, value) in [("even", even as fn(Vec3) -> f64), ("sine", sine)] {
            let (geom, s) = given(mesh.clone(), sides, value);
            let still = vec![0.0; geom.mesh.n_faces()];
            let mut t = ScalarTransport::new(geom.clone(), s.clone(), D);
            let mut en = EnergySolver::new(geom.clone(), s, D);
            let mut left = [1.0; 2];
            for _ in 0..1000 {
                left = [t.iterate(&still), en.iterate(&still)];
                if left.iter().all(|r| *r < 1e-12) {
                    break;
                }
            }
            let [now, before] = [
                t.boundary_flux(&still),
                boundary_flux(&geom, &still, &vec![D; geom.mesh.n_faces()], &t.field),
            ];
            for (wall, (out, z)) in walls.iter().zip([(-1.0, 0.0), (1.0, height)]) {
                let x = if sides.len() == 3 { lean * z } else { 0.0 };
                let exact = -out * D * slope(field == "even", x, z);
                let of = |v: &[rcfd_fv::scalar::PatchFlux]| v.iter().find(|p| p.patch == *wall).unwrap().diffusive;
                table += &format!(
                    "NUMBERS {name} | {} | {field} | {wall} | {exact:.6} | {:.6} | {:.6} | {:.6} | {:.6} | residuals {:.0e} {:.0e}\n",
                    geom.mesh.n_cells(),
                    of(&before),
                    of(&now),
                    en.heat_flow_out(wall, D),
                    en.solved_heat_flow_out(wall, &|_| D),
                    left[0],
                    left[1],
                );
            }
        }
    }
    panic!("{table}NUMBERS end: this test fails on purpose, so that the table is shown");
}
