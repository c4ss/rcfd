//! F-1225 (ADR 1462), row N1: the channel LES case of F-207 (ADR 1183 D2 to D4) with 16 x 16 x 8 cells builds one pressure
//! matrix and one AMG hierarchy in a step with two correctors.

mod common;

use common::sgs::ctx;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::pressure::coupled_pressure_builds;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_turb::create_model;
use rcfd_turb::synthetic_inflow::{InflowBc, InflowSpec, SyntheticInflow};
use std::f64::consts::PI;
use std::sync::Arc;

#[test]
fn n1_one_matrix_and_one_hierarchy_in_a_step_with_two_correctors() {
    let (n, lz, dt, nu) = ([16, 16, 8], 0.5 * PI, 0.005, 1.0 / 178.12);
    let grading = [Grading::Uniform, Grading::Symmetric(16.2272), Grading::Uniform];
    let mut m = box_mesh(n, [8.0 * PI, 2.0, lz], grading).unwrap();
    m.set_periodic("zmin", "zmax").unwrap();
    m.set_periodic("zmax", "zmin").unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
    let wall = |y: f64| y.min(2.0 - y);
    // Reichardt's profile, as in f207_channel_les.rs
    let mean = |y: f64| {
        let yp = wall(y) / nu;
        (1.0 + 0.41 * yp).ln() / 0.41 + 7.8 * (1.0 - (-yp / 11.0).exp() - (yp / 11.0) * (-yp / 3.0).exp())
    };
    let fc = geom.mesh.face_centres();
    let faces: Vec<[f64; 3]> = geom.mesh.patch("xmin").unwrap().faces().map(|f| fc[f]).collect();
    let means: Vec<[f64; 3]> = faces.iter().map(|c| [mean(c[1]), 0.0, 0.0]).collect();
    let scale = faces
        .iter()
        .map(|c| (wall(c[1]) * n[1] as f64 / 2.0).min(1.0))
        .collect();
    let mut u = VectorField::from_fn("U", &geom, |c| [mean(c[1]), 0.0, 0.0]);
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::PerFace(means.clone()))))
        .unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = PimpleSettings::piso(nu);
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::Central;
    assert_eq!((st.n_outer, st.n_correctors), (1, 2));
    let mut s = PimpleSolver::new(geom.clone(), u, p, st);
    let mut model = create_model("wale", &ctx(&geom, nu, &["ymin", "ymax"])).unwrap();
    let spec = InflowSpec {
        reynolds_stress: [[2.25, 0.0, 0.0], [0.0, 2.25, 0.0], [0.0, 0.0, 2.25]],
        length_scale: 0.11,
        spacing: lz / n[2] as f64,
        modes: 128,
        time_scale: 0.22 / 12.0,
        dt,
        seed: 1,
    };
    let mut inflow = InflowBc::new(SyntheticInflow::new(&faces, &spec).unwrap(), means, scale).unwrap();
    for step in 1..=5 {
        s.u.set_bc(&geom, "xmin", Box::new(inflow.next_bc())).unwrap();
        model.update(&s.u, &s.phi);
        s.nu_face = Some(model.nu_face());
        let before = coupled_pressure_builds();
        s.step(dt);
        let after = coupled_pressure_builds();
        assert!(s.diverged.is_none());
        println!("N1 step {step}: {before:?} to {after:?}");
        assert_eq!((after.0 - before.0, after.1 - before.1), (1, 1), "step {step}");
    }
}
