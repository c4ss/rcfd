//! F-1410 (ADR 1574): why the wall shear of the channel LES of ADR 1496 is too small. The case of ADR 1496 (B) and four runs
//! that each change one thing: S the WALE constant, M the mesh in x and z, L the length, I the time scale of the inflow.
//! The heavy runs are made in parts: `CHANNEL_RUN` (B, S, M, L, I), `CHANNEL_DIR` (state and results), `CHANNEL_HOURS` (a part
//! writes its state and stops after this time), `CHANNEL_STEPS` (the last step, 6000). `h2_...` compares the results.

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
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

// ---- the set-up of ADR 1183, copied from channel_les_f1390.rs (S1 compares the text) ----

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

// ---- the runs of F-1410 ----

/// Everything a run may change; B is the case of ADR 1496.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Run {
    n: [usize; 3],
    lx: f64,
    cw: f64,
    /// Time scale of the inflow.
    t_in: f64,
}

const B: Run = Run {
    n: FULL,
    lx: LX,
    cw: 0.325,
    t_in: 0.22 / 12.0,
};

fn run_named(name: &str) -> Run {
    match name {
        "B" => B,
        "S" => Run { cw: 0.5, ..B },
        "M" => Run { n: [192, 64, 48], ..B },
        // longer by half with cells of the same size
        "L" => Run {
            n: [192, 64, 32],
            lx: 1.5 * LX,
            ..B
        },
        "I" => Run { t_in: 0.22 / 4.0, ..B },
        _ => panic!("no run {name}"),
    }
}

/// The run on its mesh divided by `coarse`; the inflow keeps the spacing of the base mesh on every mesh.
fn build(r: &Run, coarse: [usize; 3]) -> Case {
    let n = [r.n[0] / coarse[0], r.n[1] / coarse[1], r.n[2] / coarse[2]];
    let g = [Grading::Uniform, Grading::Symmetric(RATIO), Grading::Uniform];
    let mut m = box_mesh(n, [r.lx, 2.0, LZ], g).unwrap();
    m.set_periodic("zmin", "zmax").unwrap();
    m.set_periodic("zmax", "zmin").unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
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
    st.central_implicit = true;
    let s = PimpleSolver::new(geom.clone(), u, p, st);
    let mut m = create_model("wale", &ctx(&geom, NU, &["ymin", "ymax"])).unwrap();
    m.set_coefficient("cw", r.cw).unwrap();
    let mut sp = spec(FULL[2] / coarse[2], 1);
    sp.time_scale = r.t_in;
    let gen = SyntheticInflow::new(&faces, &sp).unwrap();
    let inflow = InflowBc::new(gen, mean, scale).unwrap();
    Case { s, m, inflow }
}

/// The sums of a run: every column of cells over the channel, in blocks of steps.
struct Sums {
    nx: usize,
    ny: usize,
    first: usize,
    len: usize,
    /// Column and row of every cell, column of every wall face.
    cell: Vec<(usize, usize)>,
    wall: Vec<(usize, usize)>,
    /// Per step made: the wall shear of every column, mean over both walls and the span.
    shear: Vec<f64>,
    /// Per block of `len` steps after step `first`, then column, then row: sums of u, u^2 and p over the span.
    blocks: Vec<f64>,
    /// Largest Courant number and its step, largest speed and its step.
    peak: [f64; 4],
}

impl Sums {
    fn new(c: &Case, n: [usize; 3], lx: f64, first: usize, last: usize, len: usize) -> Self {
        let m = &c.s.geom.mesh;
        let column = |x: f64| (x / (lx / n[0] as f64)) as usize;
        let nodes = axis_coords(n[1], 2.0, Grading::Symmetric(RATIO)).unwrap();
        let row = |y: f64| nodes.partition_point(|&a| a < y) - 1;
        let cell: Vec<_> = m.cell_centres().iter().map(|c| (column(c[0]), row(c[1]))).collect();
        let fc = m.face_centres();
        let wall: Vec<_> = ["ymin", "ymax"]
            .iter()
            .flat_map(|w| m.patch(w).unwrap().faces())
            .map(|f| (f, column(fc[f][0])))
            .collect();
        assert_eq!(wall.len(), 2 * n[0] * n[2]);
        Sums {
            nx: n[0],
            ny: n[1],
            first,
            len,
            cell,
            wall,
            shear: Vec::new(),
            blocks: vec![0.0; (last - first) / len * n[0] * n[1] * 3],
            peak: [0.0; 4],
        }
    }

    fn add(&mut self, c: &Case, step: usize) {
        let g = &c.s.geom;
        let co = courant_numbers(g, &c.s.phi, DT).into_iter().fold(0.0, f64::max);
        let v = &c.s.u.values;
        let speed = v.iter().map(|v| v[0].hypot(v[1]).hypot(v[2])).fold(0.0, f64::max);
        for (k, x) in [(0, co), (2, speed)] {
            if x > self.peak[k] {
                self.peak[k] = x;
                self.peak[k + 1] = step as f64;
            }
        }
        let mut tau = vec![0.0; self.nx];
        for &(f, i) in &self.wall {
            tau[i] += NU * v[g.mesh.owner()[f]][0] / g.dn[f - g.n_internal];
        }
        let per_column = (self.wall.len() / self.nx) as f64;
        self.shear.extend(tau.iter().map(|t| t / per_column));
        if step > self.first {
            let b = (step - self.first - 1) / self.len;
            for (k, &(i, j)) in self.cell.iter().enumerate() {
                let at = ((b * self.nx + i) * self.ny + j) * 3;
                let (u, p) = (v[k][0], c.s.p.values[k]);
                self.blocks[at] += u;
                self.blocks[at + 1] += u * u;
                self.blocks[at + 2] += p;
            }
        }
    }
}

fn put(out: &mut Vec<u8>, v: &[f64]) {
    out.extend((v.len() as u64).to_le_bytes());
    v.iter().for_each(|x| out.extend(x.to_le_bytes()));
}

/// The vectors written by `put`, one after the other.
fn vectors(path: &Path) -> impl FnMut() -> Vec<f64> {
    let bytes = std::fs::read(path).unwrap();
    let mut at = 0;
    move || {
        let mut word = || {
            at += 8;
            <[u8; 8]>::try_from(&bytes[at - 8..at]).unwrap()
        };
        let n = u64::from_le_bytes(word());
        (0..n).map(|_| f64::from_le_bytes(word())).collect()
    }
}

fn write_sums(out: &mut Vec<u8>, s: &Sums) {
    put(out, &s.shear);
    put(out, &s.blocks);
    put(out, &s.peak);
}

/// The solver's state and the sums, bit for bit; the old file stays until the new one is whole.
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
    write_sums(&mut out, s);
    let new = path.with_extension("new");
    std::fs::write(&new, out).unwrap();
    std::fs::rename(new, path).unwrap();
}

/// Read a state into a new case; the inflow generator draws the steps made again.
fn read_state(path: &Path, c: &mut Case, s: &mut Sums) -> usize {
    let mut get = vectors(path);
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
    s.shear = get();
    s.blocks = get();
    s.peak = get().try_into().unwrap();
    c.s.restore(&st).unwrap();
    for _ in 0..st.step_no {
        c.inflow.next_bc();
    }
    st.step_no
}

// ---- the evaluation of ADR 1574 ----

/// The averages start after this step; blocks of this many steps.
const FIRST: usize = 1000;
const BLOCK: usize = 500;
/// The station of ADR 1183, and L's second one, as far from its outlet as the first from B's.
const STATION: f64 = 64.5 * LX / 128.0;
const SECOND: f64 = 1.5 * LX - (LX - STATION);

/// Mean and standard deviation (with `n - 1`).
fn mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0)).sqrt())
}

/// Two-sided 99 percent values of Student's t for 1 to 20 degrees of freedom.
const T99: [f64; 20] = [
    63.657, 9.925, 5.841, 4.604, 4.032, 3.707, 3.499, 3.355, 3.250, 3.169, 3.106, 3.055, 3.012, 2.977, 2.947, 2.921,
    2.898, 2.878, 2.861, 2.845,
];

/// `mean(a) - mean(b)`, its standard error, Welch's degrees of freedom and the size above which it counts.
fn compare(a: &[f64], b: &[f64]) -> [f64; 4] {
    let ((ma, sa), (mb, sb)) = (mean_sd(a), mean_sd(b));
    let (na, nb) = (a.len() as f64, b.len() as f64);
    let (va, vb) = (sa * sa / na, sb * sb / nb);
    let se = (va + vb).sqrt();
    let dof = (va + vb).powi(2) / (va * va / (na - 1.0) + vb * vb / (nb - 1.0));
    [ma - mb, se, dof, T99[(dof as usize).clamp(1, 20) - 1] * se]
}

/// The integral of the autocorrelation up to its first zero, in steps.
fn integral_steps(v: &[f64]) -> f64 {
    let (m, _) = mean_sd(v);
    let r = |k: usize| v.iter().zip(&v[k..]).map(|(a, b)| (a - m) * (b - m)).sum::<f64>() / (v.len() - k) as f64;
    let r0 = r(0);
    0.5 + (1..v.len()).map(|k| r(k) / r0).take_while(|&x| x > 0.0).sum::<f64>()
}

/// What a finished run left: its columns' centres, shear per step and sums.
struct Result {
    x: Vec<f64>,
    shear: Vec<f64>,
    blocks: Vec<f64>,
    peak: Vec<f64>,
}

impl Result {
    fn read(dir: &Path, name: &str) -> Self {
        let r = run_named(name);
        let mut get = vectors(&dir.join(format!("{name}.sums")));
        let x = (0..r.n[0]).map(|i| (i as f64 + 0.5) * r.lx / r.n[0] as f64).collect();
        Result {
            x,
            shear: get(),
            blocks: get(),
            peak: get(),
        }
    }

    fn steps(&self) -> usize {
        self.shear.len() / self.x.len()
    }

    /// Per averaged step, the wall shear over the columns that `keep` takes.
    fn series(&self, keep: impl Fn(f64) -> bool) -> Vec<f64> {
        let at: Vec<usize> = (0..self.x.len()).filter(|&i| keep(self.x[i])).collect();
        assert!(!at.is_empty());
        self.shear
            .chunks_exact(self.x.len())
            .skip(FIRST)
            .map(|c| at.iter().map(|&i| c[i]).sum::<f64>() / at.len() as f64)
            .collect()
    }

    /// The friction velocity of every block at a station.
    fn u_tau(&self, station: f64, len: usize) -> Vec<f64> {
        self.series(|x| (x - station).abs() < 1.5)
            .chunks_exact(len)
            .map(|b| mean_sd(b).0.sqrt())
            .collect()
    }

    /// The mean over the whole blocks of quantity `k` (u, u^2, p) in column `i` and row `j`.
    fn mean(&self, k: usize, i: usize, j: usize, n: [usize; 3]) -> f64 {
        let blocks = (self.steps() - FIRST) / BLOCK;
        let sum: f64 = (0..blocks)
            .map(|b| self.blocks[((b * n[0] + i) * n[1] + j) * 3 + k])
            .sum();
        sum / (blocks * BLOCK * n[2]) as f64
    }
}

/// ADR 1574, one part of one run.
#[test]
#[ignore = "heavy, ADR 1574: five runs of 5 to 11 h, in parts (CHANNEL_RUN, CHANNEL_DIR, CHANNEL_HOURS)"]
fn h1_one_run_of_the_channel_les() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let (name, dir) = (var("CHANNEL_RUN"), PathBuf::from(var("CHANNEL_DIR")));
    let hours: f64 = var("CHANNEL_HOURS").parse().unwrap();
    let last: usize = std::env::var("CHANNEL_STEPS").map_or(6000, |s| s.parse().unwrap());
    let t0 = Instant::now();
    let r = run_named(&name);
    let mut c = build(&r, [1, 1, 1]);
    let mut s = Sums::new(&c, r.n, r.lx, FIRST, 6000, BLOCK);
    let path = dir.join(format!("{name}.state"));
    let from = if path.exists() {
        read_state(&path, &mut c, &mut s)
    } else {
        0
    };
    println!("{name}: from step {from}, set-up {:.0} s", t0.elapsed().as_secs_f64());
    for step in from + 1..=last {
        advance(&mut c);
        assert!(c.s.diverged.is_none(), "{name}: diverged at step {step}, {:?}", s.peak);
        s.add(&c, step);
        if step % 100 == 0 {
            println!("{name} step {step}, {:.0} s, {:?}", t0.elapsed().as_secs_f64(), s.peak);
        }
        if step % BLOCK == 0 {
            write_state(&path, &c, &s);
            let mut out = Vec::new();
            write_sums(&mut out, &s);
            std::fs::write(dir.join(format!("{name}.sums")), out).unwrap();
            if t0.elapsed().as_secs_f64() > 3600.0 * hours {
                println!("{name}: stopped after step {step}");
                return;
            }
        }
    }
    println!("{name}: complete, {last} steps");
}

/// ADR 1574 H1 to H3, B1 and V1 from the files of the runs.
#[test]
#[ignore = "needs the results of the heavy runs, ADR 1574 (CHANNEL_DIR)"]
fn h2_which_change_moves_the_friction_velocity() {
    let dir = PathBuf::from(std::env::var("CHANNEL_DIR").expect("CHANNEL_DIR"));
    let names: Vec<&str> = ["B", "S", "M", "L", "I"]
        .into_iter()
        .filter(|n| dir.join(format!("{n}.sums")).exists())
        .collect();
    let runs: Vec<Result> = names.iter().map(|n| Result::read(&dir, n)).collect();
    let mut longest = 0.0f64;
    for (name, r) in names.iter().zip(&runs) {
        let n = run_named(name).n;
        let t = integral_steps(&r.series(|x| (x - STATION).abs() < 1.5)) * DT;
        longest = longest.max(t);
        println!("H1 {name}: {} steps, integral time {t:.3}; V1 {:?}", r.steps(), r.peak);
        for i in (0..n[0]).filter(|i| i % 8 == 0 || (r.x[*i] - STATION).abs() < 0.07) {
            let x = r.x[i];
            println!(
                "H3 {name} x {x:7.3} u_tau {:.5}",
                mean_sd(&r.series(|a| a == x)).0.sqrt()
            );
        }
        // V1: the log law of ADR 1183 D6 at the column nearest the station
        let i = (0..n[0]).min_by(|&a, &b| (r.x[a] - STATION).abs().total_cmp(&(r.x[b] - STATION).abs()));
        let i = i.unwrap();
        let ut = mean_sd(&r.series(|a| a == r.x[i])).0.sqrt();
        let nodes = axis_coords(n[1], 2.0, Grading::Symmetric(RATIO)).unwrap();
        let rows: Vec<(f64, f64)> = (0..n[1] / 2)
            .map(|j| {
                let u = 0.5 * (r.mean(0, i, j, n) + r.mean(0, i, n[1] - 1 - j, n));
                (0.5 * (nodes[j] + nodes[j + 1]) * ut / NU, u / ut)
            })
            .collect();
        println!(
            "V1 {name}: largest deviation from the log law {:.4}",
            log_law_deviation(&rows).0
        );
        // B1: the fall of the section mean of p + u^2 against the wall shear between two columns
        let section = |i: usize| -> f64 {
            (0..n[1])
                .map(|j| (r.mean(1, i, j, n) + r.mean(2, i, j, n)) * (nodes[j + 1] - nodes[j]) / 2.0)
                .sum()
        };
        let near = |x: f64| (0..n[0]).find(|&i| r.x[i] >= x).unwrap();
        let (a, b) = (near(11.2), near(20.1));
        let mean: Vec<f64> = (a..=b).map(|i| mean_sd(&r.series(|x| x == r.x[i])).0).collect();
        let shear: f64 = mean.windows(2).map(|w| 0.5 * (w[0] + w[1])).sum::<f64>() * (r.x[1] - r.x[0]);
        let fall = section(a) - section(b);
        println!(
            "B1 {name}: fall of p + u^2 {fall:.4}, wall shear {shear:.4}, ratio {:.4}",
            fall / shear
        );
    }
    let len = if 5.0 * longest > BLOCK as f64 * DT {
        2 * BLOCK
    } else {
        BLOCK
    };
    println!("H2 longest integral time {longest:.3}: blocks of {len} steps");
    let base = runs[0].u_tau(STATION, len);
    let show = |what: &str, v: &[f64]| {
        let (m, s) = mean_sd(v);
        println!("H2 {what}: u_tau {m:.5}, deviation {s:.5}, blocks {v:.5?}");
    };
    show("B", &base);
    let old: Vec<f64> = runs[0].series(|x| (x - STATION).abs() < 0.01)[..2000]
        .chunks_exact(BLOCK)
        .map(|b| mean_sd(b).0.sqrt())
        .collect();
    println!("H2 B, the column and steps of ADR 1496 (0.96465, 0.98574, 0.94865, 0.96317): {old:.5?}");
    let mut moved: Vec<(String, Vec<f64>)> = Vec::new();
    for (name, r) in names.iter().zip(&runs).skip(1) {
        moved.push((format!("{name} at the station"), r.u_tau(STATION, len)));
        if *name == "L" {
            moved.push(("L at the second station".into(), r.u_tau(SECOND, len)));
        }
    }
    for (what, v) in &moved {
        show(what, v);
        let [d, se, dof, limit] = compare(v, &base);
        let verdict = if d.abs() > limit { "MOVES" } else { "within the scatter" };
        println!(
            "H2 {what} - B: {d:+.5}, standard error {se:.5}, {dof:.1} degrees of freedom, limit {limit:.5}: {verdict}"
        );
    }
    moved.sort_by(|a, b| compare(&b.1, &base)[0].abs().total_cmp(&compare(&a.1, &base)[0].abs()));
    if let [a, b, ..] = &moved[..] {
        let [d, _, _, limit] = compare(&a.1, &b.1);
        println!("H2 the two largest, {} and {}: {d:+.5}, limit {limit:.5}", a.0, b.0);
    }
    assert!(names[0] == "B" && names.len() >= 4 && runs.iter().all(|r| r.steps() >= 3000));
}

/// ADR 1574 amendment 1, B2: 500 steps more of run B; the momentum balance of a stretch of the channel with the solver's fluxes.
#[test]
#[ignore = "known miss, ADR 1574 B2: 1.016 against 1 within 0.01; heavy, 500 steps on the full mesh from the last state of run B (CHANNEL_DIR)"]
fn b2_the_wall_shear_balances_the_fluxes_of_the_solver_known_miss() {
    let dir = PathBuf::from(std::env::var("CHANNEL_DIR").expect("CHANNEL_DIR"));
    let mut c = build(&B, [1, 1, 1]);
    let mut s = Sums::new(&c, B.n, B.lx, FIRST, 6000, BLOCK);
    assert_eq!(read_state(&dir.join("B.state"), &mut c, &mut s), 6000);
    let g = c.s.geom.clone();
    let (m, dx) = (&g.mesh, LX / 128.0);
    let (fc, area) = (m.face_centres(), m.face_area_vectors());
    let plane = |col: usize| -> Vec<usize> {
        let on = |f: &usize| (fc[*f][0] - col as f64 * dx).abs() < 1e-9;
        (0..g.n_internal).filter(on).collect()
    };
    let planes = [plane(57), plane(103)];
    let inside = |x: f64| x > 57.0 * dx && x < 103.0 * dx;
    let cells: Vec<usize> = (0..g.n_cells()).filter(|&i| inside(m.cell_centres()[i][0])).collect();
    let walls: Vec<usize> = s.wall.iter().map(|w| w.0).filter(|&f| inside(fc[f][0])).collect();
    assert_eq!([planes[0].len(), planes[1].len()], [64 * 32; 2]);
    assert_eq!((cells.len(), walls.len()), (46 * 64 * 32, 46 * 2 * 32));
    let stored = |c: &Case| {
        cells
            .iter()
            .map(|&i| m.cell_volumes()[i] * c.s.u.values[i][0])
            .sum::<f64>()
    };
    let (start, mut through, mut shear) = (stored(&c), [[0.0; 2]; 2], 0.0);
    for step in 1..=BLOCK {
        advance(&mut c);
        assert!(c.s.diverged.is_none(), "diverged at step {step}");
        for (sum, faces) in through.iter_mut().zip(&planes) {
            for &f in faces {
                let (o, n) = (m.owner()[f], m.neighbour()[f]);
                let sign = area[f][0].signum();
                sum[0] += sign * c.s.phi[f] * 0.5 * (c.s.u.values[o][0] + c.s.u.values[n][0]);
                sum[1] += sign * area[f][0] * 0.5 * (c.s.p.values[o] + c.s.p.values[n]);
            }
        }
        for &f in &walls {
            shear += NU * c.s.u.values[m.owner()[f]][0] / g.dn[f - g.n_internal] * m.face_area(f);
        }
    }
    let gain = (stored(&c) - start) / DT;
    let (momentum, pressure) = (through[0][0] - through[1][0], through[0][1] - through[1][1]);
    let ratio = (momentum + pressure - gain) / shear;
    let per = |x: f64| x / BLOCK as f64;
    println!(
        "B2 momentum {:.5}, pressure {:.5}, stored {:.5}, wall shear {:.5}, ratio {ratio:.5} (limit 0.01)",
        per(momentum),
        per(pressure),
        per(gain),
        per(shear)
    );
    assert!((ratio - 1.0).abs() <= 0.01);
}

// ---- the light checks ----

const COARSE: [usize; 3] = [8, 4, 4];

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn velocity_after(mut c: Case, steps: usize) -> Vec<u64> {
    for step in 1..=steps {
        advance(&mut c);
        assert!(c.s.diverged.is_none(), "diverged at step {step}");
    }
    bits(&c.s.u.values.concat())
}

#[test]
fn r1_a_run_in_parts_has_the_bits_of_one_in_one_piece() {
    let new = || {
        let c = build(&B, COARSE);
        let s = Sums::new(&c, [16, 16, 8], B.lx, 10, 40, 10);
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
    let path = std::env::temp_dir().join(format!("channel_les_f1410_{}.bin", std::process::id()));
    write_state(&path, &b, &sb);
    let (mut d, mut sd) = new();
    let from = read_state(&path, &mut d, &mut sd);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(from, 20);
    run(&mut d, &mut sd, 21, 40);
    assert_eq!(bits(&a.s.u.values.concat()), bits(&d.s.u.values.concat()), "velocity");
    assert_eq!(bits(&a.s.p.values), bits(&d.s.p.values), "pressure");
    assert_eq!(bits(&a.s.phi), bits(&d.s.phi), "flux");
    assert_eq!(bits(&sa.shear), bits(&sd.shear), "shear");
    assert_eq!(bits(&sa.blocks), bits(&sd.blocks), "sums");
    assert_eq!(bits(&sa.peak), bits(&sd.peak), "maxima");
    assert_eq!(sa.shear.len(), 40 * 16);
    assert!(sa.blocks.iter().step_by(3).all(|&u| u != 0.0));
}

#[test]
fn s1_the_base_is_the_case_of_adr_1496() {
    let part = |s: &str, end: &str| {
        let s = s.replace("\r\n", "\n");
        let from = s.find("const RE_TAU").unwrap();
        s[from..s[from..].find(end).unwrap() + from].trim_end().to_string()
    };
    let theirs = part(include_str!("channel_les_f1390.rs"), "// ---- the run of F-1390");
    let ours = part(include_str!("channel_les_f1410.rs"), "// ---- the runs of F-1410");
    assert!(ours.contains("fn log_law_deviation") && ours == theirs);
    let mut c = case([16, 16, 8]);
    c.s.settings.central_implicit = true;
    let mine = build(&B, COARSE);
    assert_eq!(format!("{:?}", c.s.settings), format!("{:?}", mine.s.settings));
    assert_eq!(velocity_after(c, 5), velocity_after(mine, 5));
}

#[test]
fn s2_every_run_changes_one_thing() {
    let base = velocity_after(build(&B, COARSE), 5);
    for (name, lx, n) in [
        ("S", LX, FULL),
        ("I", LX, FULL),
        ("M", LX, [192, 64, 48]),
        ("L", 1.5 * LX, [192, 64, 32]),
    ] {
        let r = run_named(name);
        assert_eq!((r.lx, r.n), (lx, n), "{name}");
        assert_eq!(r.cw == B.cw, name != "S", "{name}");
        assert_eq!(r.t_in == B.t_in, name != "I", "{name}");
        if r.n == B.n {
            assert_ne!(velocity_after(build(&r, COARSE), 5), base, "{name}");
        }
    }
    // L has the cells of B and more of them; its second station lies as far from the outlet as B's
    assert!((1.5 * LX / 192.0 - LX / 128.0).abs() < 1e-15);
    assert!(((1.5 * LX - SECOND) - (LX - STATION)).abs() < 1e-12 && (SECOND - 25.231).abs() < 1e-3);
}

#[test]
fn c1_the_comparison_on_numbers_worked_out_by_hand() {
    let near = |a: f64, b: f64| assert!((a - b).abs() <= 1e-12 * b.abs(), "{a} {b}");
    // means 3 and 1, variances 2.5 and 2.5 over 5 values: error 1, 8 degrees of freedom, limit 3.355
    let a = [1.0, 2.0, 3.0, 4.0, 5.0];
    let b = a.map(|x| x - 2.0);
    let [d, se, dof, limit] = compare(&a, &b);
    for (x, y) in [(d, 2.0), (se, 1.0), (dof, 8.0), (limit, 3.355)] {
        near(x, y);
    }
    assert!(d < limit);
    let far = compare(&a, &a.map(|x| x - 4.0));
    near(far[0], 4.0);
    assert!(far[0] > far[3]);
    // unequal: variances 1 over 3 values and 4 over 3: error^2 5/3, degrees of freedom (5/3)^2 / (1/18 + 16/18) = 50/17
    let [d, se, dof, limit] = compare(&[1.0, 2.0, 3.0], &[8.0, 10.0, 12.0]);
    for (x, y) in [
        (d, -8.0),
        (se * se, 5.0 / 3.0),
        (dof, 50.0 / 17.0),
        (limit, 9.925 * (5.0f64 / 3.0).sqrt()),
    ] {
        near(x, y);
    }
    // a square wave of period 8, 100 periods: correlation 1, 1/2, 0 (its products over whole periods)
    let wave: Vec<f64> = (0..800).map(|i| if i % 8 < 4 { 1.0 } else { -1.0 }).collect();
    let t = integral_steps(&wave);
    assert!((t - 1.0).abs() < 0.01, "{t}");
}
