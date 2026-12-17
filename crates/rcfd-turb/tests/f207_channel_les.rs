//! ADR 1183 (F-207 part P3): inflow-outflow channel LES at Re_tau 180 fed by the synthetic inflow through `InflowBc`;
//! the log law at a station beyond the developing length (H1, heavy, ignored) and the cheap checks A1, M1, P1, E1, E2.

mod common;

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

/// ADR 1183 D6: the largest `|U+/(ln(y+)/0.41 + 5.2) - 1|` over the points with `y+ >= 30`, and their number.
fn log_law_deviation(points: &[(f64, f64)]) -> (f64, usize) {
    let band: Vec<f64> = points
        .iter()
        .filter(|p| p.0 >= 30.0)
        .map(|&(yp, up)| (up / (yp.ln() / 0.41 + 5.2) - 1.0).abs())
        .collect();
    (band.iter().cloned().fold(0.0, f64::max), band.len())
}

/// [MKM] `chan180.means` rows y+ 30.019, 49.118, 98.037, 147.67 (ADR 1183, reference-data part 1183).
const MKM: [(f64, f64); 4] = [(30.019, 13.870), (49.118, 15.264), (98.037, 17.094), (147.67, 18.103)];

#[test]
fn e1_log_law_evaluator_on_dns_points() {
    let (d, n) = log_law_deviation(&MKM);
    println!("E1 largest deviation {d:.6} over {n} points");
    assert_eq!(n, 4);
    assert!((d - 0.043350).abs() <= 1e-5);
    assert!(d <= 0.05);
}

#[test]
fn e2_log_law_evaluator_rejects_a_shifted_profile() {
    let shifted: Vec<(f64, f64)> = MKM.iter().map(|&(y, u)| (y, 1.02 * u)).collect();
    let (d, n) = log_law_deviation(&shifted);
    println!("E2 largest deviation {d:.6} over {n} points");
    assert_eq!(n, 4);
    assert!(d >= 0.05);
}

#[test]
fn a1_adapter_returns_generator_values_bit_for_bit() {
    let geom = geometry(FULL);
    let faces = inlet_centres(&geom);
    let n = faces.len();
    // (i) mean 0, scale 1
    let mut a = InflowBc::new(
        SyntheticInflow::new(&faces, &spec(32, 1)).unwrap(),
        vec![[0.0; 3]; n],
        vec![1.0; n],
    )
    .unwrap();
    let mut g = SyntheticInflow::new(&faces, &spec(32, 1)).unwrap();
    for _ in 0..20 {
        let FixedValue(Profile::PerFace(v)) = a.next_bc() else {
            panic!("per-face profile expected")
        };
        assert!(
            v.iter().zip(g.step()).all(|(x, y)| x == y),
            "(i) adapter differs from the generator"
        );
    }
    // (ii) the mean and scale of D3, bits
    let (mean, scale) = mean_and_scale(&faces, FULL[1]);
    assert!(scale.iter().any(|&s| s < 1.0), "no ramped face");
    let mut a = InflowBc::new(
        SyntheticInflow::new(&faces, &spec(32, 1)).unwrap(),
        mean.clone(),
        scale.clone(),
    )
    .unwrap();
    let mut g = SyntheticInflow::new(&faces, &spec(32, 1)).unwrap();
    for _ in 0..20 {
        let FixedValue(Profile::PerFace(v)) = a.next_bc() else {
            panic!("per-face profile expected")
        };
        let u = g.step();
        for f in 0..n {
            for k in 0..3 {
                let want = mean[f][k] + scale[f] * u[f][k];
                assert_eq!(v[f][k].to_bits(), want.to_bits(), "(ii) face {f} component {k}");
            }
        }
    }
    // (iii) control: another seed differs
    let mut g1 = SyntheticInflow::new(&faces, &spec(32, 1)).unwrap();
    let mut g2 = SyntheticInflow::new(&faces, &spec(32, 2)).unwrap();
    let u1 = g1.step().to_vec();
    assert!(u1
        .iter()
        .zip(g2.step())
        .any(|(x, y)| (0..3).any(|k| x[k].to_bits() != y[k].to_bits())));
}

#[test]
fn m1_short_run_conserves_mass() {
    let mut c = case([16, 16, 8]);
    let g = c.s.geom.clone();
    let sf = g.mesh.face_area_vectors();
    let inlet: Vec<usize> = g.mesh.patch("xmin").unwrap().faces().collect();
    let (mut worst_net, mut worst_in) = (0.0f64, 0.0f64);
    for step in 1..=20 {
        let vals = advance(&mut c);
        assert!(c.s.diverged.is_none(), "diverged at step {step}");
        let q: f64 = inlet.iter().map(|&f| c.s.phi[f]).sum();
        let net: f64 = (g.n_internal..g.mesh.n_faces()).map(|f| c.s.phi[f]).sum();
        let want: f64 = inlet
            .iter()
            .zip(&vals)
            .map(|(&f, v)| v[0] * sf[f][0] + v[1] * sf[f][1] + v[2] * sf[f][2])
            .sum();
        worst_net = worst_net.max(net.abs() / q.abs());
        worst_in = worst_in.max((q - want).abs() / want.abs());
    }
    println!(
        "M1 largest net boundary flux / inlet flux {worst_net:.3e}; inlet flux against the adapter {worst_in:.3e}"
    );
    assert!(worst_net <= 3.08e-4);
    assert!(worst_in <= 1e-12);
}

/// Registered P1 (ADR 1183). Missed: mean step 42.349 s against the limit 17.8 s, local run of addendum 1.
#[test]
#[ignore = "known miss: ADR 1183 addendum 1, mean step 42.3 s against 17.8 s"]
fn p1_timing_probe_full_mesh_known_miss() {
    let t0 = Instant::now();
    let mut c = case(FULL);
    let setup = t0.elapsed().as_secs_f64();
    let mut times = Vec::new();
    for _ in 0..10 {
        let t = Instant::now();
        advance(&mut c);
        times.push(t.elapsed().as_secs_f64());
    }
    let mean = times[1..].iter().sum::<f64>() / 9.0;
    println!(
        "P1 set-up {setup:.1} s; step times {times:.2?} s; mean of steps 2 to 10 {mean:.3} s; 3000 steps {:.2} h",
        (setup + 3000.0 * mean) / 3600.0
    );
    assert!(c.s.diverged.is_none());
    assert!(mean <= 17.8);
}

/// ADR 1183 H1: 3000 steps; the station x = 64.5 LX/128, the window steps 1001 to 3000.
#[test]
#[ignore = "heavy: ADR 1183 H1, about 1.2 to 3.7 h on 4 threads; the lead schedules it"]
fn h1_channel_les_recovers_log_law_after_developing_length() {
    let t0 = Instant::now();
    let mut c = case(FULL);
    let g = c.s.geom.clone();
    let dx = LX / FULL[0] as f64;
    let xs = 64.5 * dx;
    let nodes = axis_coords(FULL[1], 2.0, Grading::Symmetric(RATIO)).unwrap();
    let yc: Vec<f64> = nodes.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
    let cc = g.mesh.cell_centres();
    let station: Vec<(usize, usize)> = (0..g.n_cells())
        .filter(|&i| (cc[i][0] - xs).abs() < 0.5 * dx)
        .map(|i| (i, yc.iter().position(|&y| (y - cc[i][1]).abs() < 1e-9).unwrap()))
        .collect();
    assert_eq!(station.len(), FULL[1] * FULL[2]);
    let fc = g.mesh.face_centres();
    let walls: Vec<usize> = ["ymin", "ymax"]
        .iter()
        .flat_map(|w| g.mesh.patch(w).unwrap().faces())
        .filter(|&f| (fc[f][0] - xs).abs() < 0.5 * dx)
        .collect();
    assert_eq!(walls.len(), 2 * FULL[2]);
    let (mut usum, mut tau, mut n) = (vec![0.0; FULL[1]], 0.0, 0usize);
    for step in 1..=3000 {
        advance(&mut c);
        assert!(c.s.diverged.is_none(), "diverged at step {step}");
        if step > 1000 {
            for &(i, j) in &station {
                usum[j] += c.s.u.values[i][0];
            }
            for &f in &walls {
                tau += NU * c.s.u.values[g.mesh.owner()[f]][0] / g.dn[f - g.n_internal];
            }
            n += 1;
        }
        if step % 250 == 0 {
            println!("H1 step {step}, {:.0} s", t0.elapsed().as_secs_f64());
        }
    }
    let u_tau = (tau / (n * walls.len()) as f64).sqrt();
    let per_row = (n * FULL[2]) as f64;
    let mut points = Vec::new();
    for j in 0..FULL[1] / 2 {
        let u = (usum[j] + usum[FULL[1] - 1 - j]) / (2.0 * per_row);
        let (yp, up) = (wall_dist(yc[j]) * u_tau / NU, u / u_tau);
        let ll = yp.ln() / 0.41 + 5.2;
        println!(
            "H1 d {:.5} y+ {yp:8.3} U+ {up:8.4} log {ll:8.4} dev {:+.5}",
            wall_dist(yc[j]),
            up / ll - 1.0
        );
        points.push((yp, up));
    }
    let (dev, rows) = log_law_deviation(&points);
    println!(
        "H1 u_tau {u_tau:.5} (target 1); rows with y+ >= 30: {rows}; largest deviation {dev:.5} (limit 0.05); {:.0} s",
        t0.elapsed().as_secs_f64()
    );
    assert!(rows >= 1);
    assert!(dev <= 0.05);
}
