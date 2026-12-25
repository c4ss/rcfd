//! F-1390 (ADR 1496): the channel LES of ADR 1183 (F-207, H1) with the central convection in the matrix
//! (`PimpleSettings::central_implicit`, ADR 1471), everything else as registered there. H1 is made in two parts of 1500 steps
//! (`CHANNEL_PART=1`, then `2`, state in `CHANNEL_STATE`); R1 shows that a run in parts has the bits of one in one piece, S1 that
//! the set-up is that of ADR 1183.

mod common;

use common::sgs::ctx;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::{courant_numbers, TimeScheme};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{axis_coords, box_mesh, Grading};
use rcfd_turb::synthetic_inflow::{InflowBc, InflowSpec, SyntheticInflow};
use rcfd_turb::{create_model, TurbulenceModel};
use std::f64::consts::PI;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

// ---- the set-up of ADR 1183, copied from f207_channel_les.rs (S1 compares the text) ----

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

// ---- the run of F-1390 ----

/// The case of ADR 1183 with the one setting of F-1390.
fn case_f1390(n: [usize; 3]) -> Case {
    let mut c = case(n);
    c.s.settings.central_implicit = true;
    c
}

/// The sums of H1 and the maxima of V1.
struct Sums {
    first: usize,
    station: Vec<(usize, usize)>,
    walls: Vec<usize>,
    steps: usize,
    /// Per block of steps: the wall shear sum, the steps, then the velocity sum of every row.
    blocks: Vec<Vec<f64>>,
    /// Largest Courant number and its step, largest speed and its step.
    peak: [f64; 4],
}

impl Sums {
    /// The station of ADR 1183 D5; averages after step `first`, in blocks of `len` steps up to `last`.
    fn new(c: &Case, n: [usize; 3], first: usize, last: usize, len: usize) -> Self {
        let g = &c.s.geom;
        let dx = LX / n[0] as f64;
        let xs = (n[0] as f64 / 2.0 + 0.5) * dx;
        let nodes = axis_coords(n[1], 2.0, Grading::Symmetric(RATIO)).unwrap();
        let yc: Vec<f64> = nodes.windows(2).map(|w| 0.5 * (w[0] + w[1])).collect();
        let cc = g.mesh.cell_centres();
        let station: Vec<(usize, usize)> = (0..g.n_cells())
            .filter(|&i| (cc[i][0] - xs).abs() < 0.5 * dx)
            .map(|i| (i, yc.iter().position(|&y| (y - cc[i][1]).abs() < 1e-9).unwrap()))
            .collect();
        assert_eq!(station.len(), n[1] * n[2]);
        let fc = g.mesh.face_centres();
        let walls: Vec<usize> = ["ymin", "ymax"]
            .iter()
            .flat_map(|w| g.mesh.patch(w).unwrap().faces())
            .filter(|&f| (fc[f][0] - xs).abs() < 0.5 * dx)
            .collect();
        assert_eq!(walls.len(), 2 * n[2]);
        Sums {
            first,
            station,
            walls,
            steps: len,
            blocks: vec![vec![0.0; n[1] + 2]; (last - first) / len],
            peak: [0.0; 4],
        }
    }

    fn add(&mut self, c: &Case, step: usize) {
        let g = &c.s.geom;
        let co = courant_numbers(g, &c.s.phi, DT).into_iter().fold(0.0, f64::max);
        let speed =
            c.s.u
                .values
                .iter()
                .map(|v| v[0].hypot(v[1]).hypot(v[2]))
                .fold(0.0, f64::max);
        for (k, x) in [(0, co), (2, speed)] {
            if x > self.peak[k] {
                self.peak[k] = x;
                self.peak[k + 1] = step as f64;
            }
        }
        if step > self.first {
            let b = &mut self.blocks[(step - self.first - 1) / self.steps];
            for &f in &self.walls {
                b[0] += NU * c.s.u.values[g.mesh.owner()[f]][0] / g.dn[f - g.n_internal];
            }
            b[1] += 1.0;
            for &(i, j) in &self.station {
                b[2 + j] += c.s.u.values[i][0];
            }
        }
    }

    /// The friction velocity and the points `(y+, U+)` of the rows up to the centre, over the given blocks.
    fn profile(&self, blocks: &[Vec<f64>], n: [usize; 3]) -> (f64, Vec<(f64, f64)>) {
        let sum = |k: usize| blocks.iter().map(|b| b[k]).sum::<f64>();
        let nodes = axis_coords(n[1], 2.0, Grading::Symmetric(RATIO)).unwrap();
        let u_tau = (sum(0) / (sum(1) * self.walls.len() as f64)).sqrt();
        let points = (0..n[1] / 2)
            .map(|j| {
                let u = (sum(2 + j) + sum(1 + n[1] - j)) / (2.0 * sum(1) * n[2] as f64);
                (0.5 * (nodes[j] + nodes[j + 1]) * u_tau / NU, u / u_tau)
            })
            .collect();
        (u_tau, points)
    }
}

fn put(out: &mut Vec<u8>, v: &[f64]) {
    out.extend((v.len() as u64).to_le_bytes());
    v.iter().for_each(|x| out.extend(x.to_le_bytes()));
}

/// The solver's state and the sums, bit for bit.
fn write_state(path: &Path, c: &Case, s: &Sums) {
    let st = c.s.snapshot();
    let mut out = Vec::new();
    put(&mut out, &[st.time, st.step_no as f64]);
    put(&mut out, &st.u.concat());
    put(&mut out, &st.p);
    put(&mut out, &st.phi);
    for h in st.hist_u.iter().chain([&st.phi_hist]) {
        put(&mut out, &h.old);
        put(&mut out, h.older.as_ref().unwrap());
        put(&mut out, h.oldest.as_ref().unwrap());
        put(&mut out, &[h.dt_old.unwrap(), h.dt_older.unwrap()]);
    }
    put(&mut out, &s.blocks.concat());
    put(&mut out, &s.peak);
    std::fs::write(path, out).unwrap();
}

/// Read a state into a new case; the inflow generator draws the steps made again.
fn read_state(path: &Path, c: &mut Case, s: &mut Sums) -> usize {
    let bytes = std::fs::read(path).unwrap();
    let mut at = 0;
    let mut word = || {
        at += 8;
        <[u8; 8]>::try_from(&bytes[at - 8..at]).unwrap()
    };
    let mut get = || -> Vec<f64> {
        let n = u64::from_le_bytes(word());
        (0..n).map(|_| f64::from_le_bytes(word())).collect()
    };
    let mut st = c.s.snapshot();
    let clock = get();
    (st.time, st.step_no) = (clock[0], clock[1] as usize);
    st.u = get().chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect();
    st.p = get();
    st.phi = get();
    for h in st.hist_u.iter_mut().chain([&mut st.phi_hist]) {
        h.old = get();
        h.older = Some(get());
        h.oldest = Some(get());
        let dt = get();
        (h.dt_old, h.dt_older) = (Some(dt[0]), Some(dt[1]));
    }
    let width = s.blocks[0].len();
    s.blocks = get().chunks_exact(width).map(|b| b.to_vec()).collect();
    s.peak = get().try_into().unwrap();
    c.s.restore(&st).unwrap();
    for _ in 0..st.step_no {
        c.inflow.next_bc();
    }
    st.step_no
}

/// ADR 1496 H1 and V1, one part of 1500 steps: `CHANNEL_PART` 1 writes `CHANNEL_STATE`, 2 goes on from it and evaluates.
#[test]
#[ignore = "known miss, ADR 1496 H1: largest deviation from the log law 0.0847 against 0.05; heavy, two parts of about 1.2 h each (CHANNEL_PART, CHANNEL_STATE)"]
fn h1_channel_les_with_central_implicit_against_the_log_law_known_miss() {
    let part: usize = std::env::var("CHANNEL_PART").expect("CHANNEL_PART").parse().unwrap();
    let path = std::env::var("CHANNEL_STATE").expect("CHANNEL_STATE");
    let t0 = Instant::now();
    let mut c = case_f1390(FULL);
    let mut s = Sums::new(&c, FULL, 1000, 3000, 500);
    let from = if part == 2 {
        read_state(Path::new(&path), &mut c, &mut s)
    } else {
        0
    };
    assert_eq!(from, 1500 * (part - 1));
    println!("H1 part {part}: set-up {:.0} s", t0.elapsed().as_secs_f64());
    for step in from + 1..=1500 * part {
        advance(&mut c);
        assert!(
            c.s.diverged.is_none(),
            "diverged at step {step}, maxima so far {:?}",
            s.peak
        );
        s.add(&c, step);
        if step % 50 == 0 {
            let p = s.peak;
            println!(
                "H1 step {step}, {:.0} s, so far Courant {:.3} (step {}), speed {:.2} (step {})",
                t0.elapsed().as_secs_f64(),
                p[0],
                p[1],
                p[2],
                p[3]
            );
        }
    }
    if part == 1 {
        return write_state(Path::new(&path), &c, &s);
    }
    for (k, b) in s.blocks.iter().enumerate() {
        let (u_tau, points) = s.profile(std::slice::from_ref(b), FULL);
        let dev = log_law_deviation(&points).0;
        println!("H1 block {} of 4: u_tau {u_tau:.5}, largest deviation {dev:.5}", k + 1);
    }
    let (u_tau, points) = s.profile(&s.blocks, FULL);
    for (yp, up) in &points {
        let ll = yp.ln() / 0.41 + 5.2;
        println!("H1 y+ {yp:8.3} U+ {up:8.4} log {ll:8.4} dev {:+.5}", up / ll - 1.0);
    }
    let (dev, rows) = log_law_deviation(&points);
    println!(
        "V1 largest Courant number {:.4} at step {}, largest speed {:.3} at step {}",
        s.peak[0], s.peak[1], s.peak[2], s.peak[3]
    );
    println!("H1 u_tau {u_tau:.5} (target 1); rows with y+ >= 30: {rows}; largest deviation {dev:.5} (limit 0.05)");
    assert!(rows >= 1);
    assert!(dev <= 0.05);
}

#[test]
fn r1_a_run_in_parts_has_the_bits_of_one_in_one_piece() {
    let n = [16, 16, 8];
    let new = || {
        let c = case_f1390(n);
        let s = Sums::new(&c, n, 10, 40, 10);
        (c, s)
    };
    let run = |c: &mut Case, s: &mut Sums, from: usize, to: usize| {
        for step in from..=to {
            advance(c);
            assert!(c.s.diverged.is_none(), "diverged at step {step}");
            s.add(c, step);
        }
    };
    let (mut a, mut sa) = new();
    run(&mut a, &mut sa, 1, 40);
    let (mut b, mut sb) = new();
    run(&mut b, &mut sb, 1, 20);
    let path = std::env::temp_dir().join(format!("channel_les_f1390_{}.bin", std::process::id()));
    write_state(&path, &b, &sb);
    let (mut d, mut sd) = new();
    let from = read_state(&path, &mut d, &mut sd);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(from, 20);
    run(&mut d, &mut sd, 21, 40);
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&a.s.u.values.concat()), bits(&d.s.u.values.concat()), "velocity");
    assert_eq!(bits(&a.s.p.values), bits(&d.s.p.values), "pressure");
    assert_eq!(bits(&a.s.phi), bits(&d.s.phi), "flux");
    assert_eq!(bits(&sa.blocks.concat()), bits(&sd.blocks.concat()), "sums");
    assert_eq!(bits(&sa.peak), bits(&sd.peak), "maxima");
    assert!(sa.blocks.iter().all(|b| b[1] == 10.0) && sa.peak[0] > 0.0);
    println!("R1 40 steps against 20 + 20: equal bits; maxima {:?}", sa.peak);
}

#[test]
fn s1_the_set_up_is_that_of_adr_1183_but_for_the_option() {
    // the text of the set-up, of the time step and of the evaluator
    let part = |s: &str, end: &str| {
        let s = s.replace("\r\n", "\n");
        let from = s.find("const RE_TAU").unwrap();
        s[from..s[from..].find(end).unwrap() + from].trim_end().to_string()
    };
    let theirs = part(include_str!("f207_channel_les.rs"), "/// [MKM]");
    let ours = part(include_str!("channel_les_f1390.rs"), "// ---- the run of F-1390");
    assert!(ours.contains("fn log_law_deviation") && ours == theirs);
    // the settings the solver runs with
    let mut c = case_f1390([16, 16, 8]);
    assert!(c.s.settings.central_implicit);
    c.s.settings.central_implicit = false;
    assert_eq!(
        format!("{:?}", c.s.settings),
        format!("{:?}", case([16, 16, 8]).s.settings)
    );
    println!("S1 the set-up is that of ADR 1183, central_implicit apart");
}
