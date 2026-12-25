//! ADR 1530 (F-1396): the switch of the Spalart-Allmaras wall mode `Auto` at y+ 5 is a step in the model. At y+ above
//! `fix_y_plus` the wall cell takes nuTilde of Spalding's law, below it solves the transport equation, and the two values are not
//! the same. On the NACA 0012 at 15 degrees one wall cell sits at this step (`rcfd-api`, `sa_wall_switch_aerofoil_f1396`).
//!
//! The mesh builder is reduced from `sa_destruction_newton_f1384.rs`. Every limit is registered in ADR 1530.

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::{FvGeometry, VectorField, ZeroGradient};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::sa::nutilde_from_nut;
use rcfd_turb::wall::SpaldingLaw;
use rcfd_turb::{SaDestruction, SpalartAllmaras};
use std::sync::Arc;

const NU: f64 = 2.0e-7;
/// Cells along and across the channel, and its height.
const N: (usize, usize) = (8, 12);
const HEIGHT: f64 = 0.01;
/// Half the relative distance of the two y+ of a pair.
const EPS: f64 = 1e-6;

/// A channel of `N` cells, 1 long, with the wall `ymin`.
fn channel() -> Mesh {
    let (nx, ny) = N;
    let pid = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut points: Vec<Vec3> = Vec::new();
    for z in [0.0, 0.25] {
        for j in 0..=ny {
            for i in 0..=nx {
                points.push([i as f64 / nx as f64, HEIGHT * j as f64 / ny as f64, z]);
            }
        }
    }
    let mut specs: Vec<BoundarySpec> = ["xmin", "xmax", "ymin", "ymax", "frontAndBack"]
        .iter()
        .map(|n| BoundarySpec {
            name: n.to_string(),
            kind: if *n == "frontAndBack" {
                PatchKind::Empty
            } else {
                PatchKind::Wall
            },
            faces: vec![],
        })
        .collect();
    let mut cells = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let p: Vec<usize> = (0..8).map(|c| pid(i + (c & 1), j + ((c >> 1) & 1), c >> 2)).collect();
            let faces = vec![
                vec![p[0], p[2], p[6], p[4]],
                vec![p[1], p[3], p[7], p[5]],
                vec![p[0], p[1], p[5], p[4]],
                vec![p[2], p[3], p[7], p[6]],
                vec![p[0], p[1], p[3], p[2]],
                vec![p[4], p[5], p[7], p[6]],
            ];
            let free = [i == 0, i + 1 == nx, j == 0, j + 1 == ny, true, true];
            for (d, f) in faces.iter().enumerate() {
                if free[d] {
                    specs[d.min(4)].faces.push(f.clone());
                }
            }
            cells.push(faces);
        }
    }
    Mesh::from_cell_faces(points, &cells, &specs).unwrap()
}

/// Settled nuTilde/nu of the wall cell in the middle of the channel whose fixed linear profile has `y_plus` there. The far side has
/// a zero gradient of nuTilde.
fn wall_cell(y_plus: f64) -> f64 {
    let (chi, largest) = settle(y_plus, false);
    assert!(largest < 1e5, "y+ {y_plus}: nuTilde/nu up to {largest:.3e}");
    chi
}

/// nuTilde/nu of the wall cell and the largest one; `first_set_up` fixes nuTilde at 50 nu on the far side (ADR 1530, amendment 1).
fn settle(y_plus: f64, first_set_up: bool) -> (f64, f64) {
    let geom = Arc::new(FvGeometry::new(Arc::new(channel())).unwrap());
    let y1 = 0.5 * HEIGHT / N.1 as f64;
    let u1 = y_plus * NU / y1 * SpaldingLaw::default().u_plus(y_plus);
    let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
    for (v, c) in u.values.iter_mut().zip(geom.mesh.cell_centres()) {
        v[0] = u1 * c[1] / y1;
    }
    u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    for patch in ["xmin", "xmax", "ymax"] {
        u.set_bc(&geom, patch, Box::new(ZeroGradient)).unwrap();
    }
    let phi = vec![0.0; geom.mesh.owner().len()];
    let mut m = SpalartAllmaras::new(geom.clone(), NU, &["ymin"], 50.0 * NU).unwrap();
    if first_set_up {
        m.nutilde
            .set_bc(&geom, "ymax", Box::new(FixedValue::scalar(50.0 * NU)))
            .unwrap();
    }
    m.destruction = SaDestruction::Newton;
    m.solver.tol_abs = 1e-30;
    m.solver.tol_rel = 1e-12;
    let mut sweeps = 0;
    let mut change = f64::INFINITY;
    while sweeps < 5000 && change >= 1e-10 {
        sweeps += 1;
        let old = m.nutilde.values.clone();
        m.update(&u, &phi);
        // of nuTilde itself: the eddy viscosity is capped, so its change also vanishes when nuTilde runs away
        change = (m.nutilde.values.iter().zip(&old))
            .map(|(a, b)| ((a - b) / b).abs())
            .fold(0.0, f64::max);
    }
    let c = N.0 / 2;
    let largest = m.nutilde.values.iter().fold(0f64, |a, &b| a.max(b)) / NU;
    println!(
        "y+ {y_plus:.6} (model {:.9}): {sweeps} sweeps, nuTilde/nu {:.9}, largest {largest:.4e}",
        m.y_plus()[c],
        m.nutilde.values[c] / NU
    );
    assert!(change < 1e-10, "y+ {y_plus}: not settled, change {change:.3e}");
    (m.nutilde.values[c] / NU, largest)
}

/// Relative difference of the settled wall-cell nuTilde of the two sides of `y_plus`, and the value above it.
fn pair(y_plus: f64) -> (f64, f64) {
    let (below, above) = (wall_cell(y_plus * (1.0 - EPS)), wall_cell(y_plus * (1.0 + EPS)));
    let d = (above / below - 1.0).abs();
    println!("around y+ {y_plus}: relative difference {d:.3e}");
    (d, above)
}

/// F1: a change of y+ by 2e-6 across 5 changes the settled nuTilde of the wall cell by a tenth or more.
#[test]
fn f1_the_wall_cell_steps_at_y_plus_5() {
    let (d, _) = pair(5.0);
    assert!(d >= 0.1, "F1: {d:.3e}");
}

/// F2: the same change of y+ elsewhere does not.
#[test]
fn f2_there_is_no_step_beside_it() {
    for y_plus in [4.5, 5.5] {
        let (d, _) = pair(y_plus);
        assert!(d <= 1e-4, "F2 at {y_plus}: {d:.3e}");
    }
}

/// F3: above 5 the wall cell has the nuTilde whose eddy viscosity is that of Spalding's law.
#[test]
fn f3_above_it_the_cell_has_the_value_of_the_law() {
    let y_plus = 5.0 * (1.0 + EPS);
    let law = SpaldingLaw::default();
    let want = nutilde_from_nut(NU * (law.dy_du(law.u_plus(y_plus)) - 1.0), NU, 7.1) / NU;
    let got = wall_cell(y_plus);
    println!("F3: {got:.9} against {want:.9}");
    assert!((got / want - 1.0).abs() <= 1e-6, "F3: {got} against {want}");
}

/// The set-up registered first: nuTilde runs away to about 1e8 nu, and F2 and F3 miss.
#[test]
#[ignore = "ADR 1530 known miss: the first set-up of F1 to F3, corrected by amendment 1"]
fn first_set_up_known_miss() {
    let (below, above) = (settle(4.5 * (1.0 - EPS), true), settle(4.5 * (1.0 + EPS), true));
    let d = (above.0 / below.0 - 1.0).abs();
    assert!(d <= 1e-4, "F2 at 4.5: {d:.3e}, largest nuTilde/nu {:.3e}", above.1);
}
