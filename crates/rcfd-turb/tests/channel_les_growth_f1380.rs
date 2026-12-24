//! F-1380 (ADR 1471 C1): the channel LES set-up of ADR 1183 (`f207_channel_les.rs`; `piso`, BDF2, central, WALE) on 128 x 16 x 8
//! cells grows and stops at Courant numbers below 1; with `PimpleSettings::central_implicit` it runs on.

use common::sgs::ctx;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{axis_coords, box_mesh, Grading};
use rcfd_turb::synthetic_inflow::{InflowBc, InflowSpec, SyntheticInflow};
use rcfd_turb::{create_model, TurbulenceModel};
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

const RE_TAU: f64 = 178.12;
const NU: f64 = 1.0 / RE_TAU;
const DT: f64 = 0.005;
const LX: f64 = 8.0 * PI;
const LZ: f64 = 0.5 * PI;
const RATIO: f64 = 16.2272;
const FULL: [usize; 3] = [128, 64, 32];

/// Reichardt's profile (reference-data line 152).
fn reichardt(yp: f64) -> f64 {
    (1.0 + 0.41 * yp).ln() / 0.41 + 7.8 * (1.0 - (-yp / 11.0).exp() - (yp / 11.0) * (-yp / 3.0).exp())
}

fn wall_dist(y: f64) -> f64 {
    y.min(2.0 - y)
}

fn geometry(n: [usize; 3]) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Symmetric(RATIO), Grading::Uniform];
    let mut m = box_mesh(n, [LX, 2.0, LZ], g).unwrap();
    m.set_periodic("zmin", "zmax").unwrap();
    m.set_periodic("zmax", "zmin").unwrap();
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn inlet_centres(geom: &FvGeometry) -> Vec<[f64; 3]> {
    let fc = geom.mesh.face_centres();
    geom.mesh.patch("xmin").unwrap().faces().map(|f| fc[f]).collect()
}

/// ADR 1183 D3: the generator spec for a mesh of `nz` spanwise cells.
fn spec(nz: usize, seed: u64) -> InflowSpec {
    InflowSpec {
        reynolds_stress: [[2.25, 0.0, 0.0], [0.0, 2.25, 0.0], [0.0, 0.0, 2.25]],
        length_scale: 0.11,
        spacing: LZ / nz as f64,
        modes: 128,
        time_scale: 0.22 / 12.0,
        dt: DT,
        seed,
    }
}

/// ADR 1183 D3: Reichardt mean and the ramp to zero at the wall over `2/ny`.
fn mean_and_scale(faces: &[[f64; 3]], ny: usize) -> (Vec<[f64; 3]>, Vec<f64>) {
    let mean = faces
        .iter()
        .map(|c| [reichardt(RE_TAU * wall_dist(c[1])), 0.0, 0.0])
        .collect();
    let scale = faces
        .iter()
        .map(|c| (wall_dist(c[1]) / (2.0 / ny as f64)).min(1.0))
        .collect();
    (mean, scale)
}

struct Case {
    s: PimpleSolver,
    m: Box<dyn TurbulenceModel>,
    inflow: InflowBc,
}

/// ADR 1183 D2 to D4.
fn case(n: [usize; 3]) -> Case {
    let geom = geometry(n);
    let faces = inlet_centres(&geom);
    let (mean, scale) = mean_and_scale(&faces, n[1]);
    let mut u = VectorField::from_fn("U", &geom, |c| [reichardt(RE_TAU * wall_dist(c[1])), 0.0, 0.0]);
    for w in ["ymin", "ymax"] {
        u.set_bc(&geom, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    }
    u.set_bc(&geom, "xmin", Box::new(FixedValue(Profile::PerFace(mean.clone()))))
        .unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = PimpleSettings::piso(NU);
    st.time_scheme = TimeScheme::Bdf2;
    st.convection = ConvScheme::Central;
    let s = PimpleSolver::new(geom.clone(), u, p, st);
    let m = create_model("wale", &ctx(&geom, NU, &["ymin", "ymax"])).unwrap();
    let gen = SyntheticInflow::new(&faces, &spec(n[2], 1)).unwrap();
    let inflow = InflowBc::new(gen, mean, scale).unwrap();
    Case { s, m, inflow }
}

/// One time step: the inlet values of this step, the model, the solver. Returns the inlet values.
fn advance(c: &mut Case) -> Vec<[f64; 3]> {
    let bc = c.inflow.next_bc();
    let vals = match &bc.0 {
        Profile::PerFace(v) => v.clone(),
        Profile::Uniform(_) => unreachable!(),
    };
    c.s.u.set_bc(&c.s.geom, "xmin", Box::new(bc)).unwrap();
    c.m.update(&c.s.u, &c.s.phi);
    c.s.nu_face = Some(c.m.nu_face());
    c.s.step(DT);
    vals
}

/// The largest speed over 300 steps, or until it passes `stop`; and the steps made.
fn largest_speed(implicit: bool, stop: f64) -> (f64, usize) {
    let mut c = case([128, 16, 8]);
    c.s.settings.central_implicit = implicit;
    let mut peak = 0.0f64;
    for n in 1..=300 {
        advance(&mut c);
        let u = &c.s.u.values;
        if c.s.diverged.is_some() || u.iter().flatten().any(|x| !x.is_finite()) {
            return (f64::INFINITY, n);
        }
        peak = u.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(peak, f64::max);
        if peak > stop {
            return (peak, n);
        }
    }
    (peak, 300)
}

#[test]
fn c1_the_channel_les_set_up_grows_and_the_option_stops_it() {
    let (default, n) = largest_speed(false, 100.0);
    println!("C1 default: largest speed {default:.1} at step {n} (passes 100)");
    let (option, n) = largest_speed(true, 100.0);
    println!("C1 central_implicit: largest speed {option:.1} over {n} steps (below 40)");
    assert!(default > 100.0 && option < 40.0);
}
