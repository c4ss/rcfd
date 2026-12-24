//! ADR 1476 (F-1221): the Spalart-Allmaras flat plate on three nested NASA TMR grids that all converge (3264, 13056 and 52224
//! cells, linear-upwind nuTilde, symmetry run-up), and the diagnosis of the limit cycle of the 816-cell grid (ADR 1167).
//!
//! The mesh builder and the settings are copied from `flat_plate_sa_f041_mesh_study.rs` (ADR 1167), which is not changed. Every
//! limit is registered in ADR 1476. `F1221_THREADS` sets how many runs of the diagnosis go at a time (2).
//!
//! `cargo test --release -p rcfd-turb --test flat_plate_sa_f1221_mesh_study -- --ignored --nocapture <test>`

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::{SLimiter, SaWallMode, SpalartAllmaras};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const NU: f64 = 2.0e-7;
const TMR_AXES: &str = include_str!("../../../validation-data/reference/w34c_tmr_flatplate_545x385_axes.csv");
/// CFL3D SA at x = 0.97 (ADR 0014).
const TMR_SA_CF_097: f64 = 2.70565e-3;
/// Cf at `X_CONV` of (cells, CFL3D, FUN3D): `docs/reference-data.d/1167-F-041.part`.
const X_CONV: f64 = 0.970084071;
const TMR_CODES: [(usize, f64, f64); 4] = [
    (816, 2.79568508e-3, 2.66737774e-3),
    (3264, 2.72834697e-3, 2.69497594e-3),
    (13056, 2.71115173e-3, 2.70215403e-3),
    (52224, 2.70673749e-3, 2.70448475e-3),
];

fn power(x: f64) -> f64 {
    0.0576 * (x / NU).powf(-0.2)
}

fn white(x: f64) -> f64 {
    0.455 / (0.06 * x / NU).ln().powi(2)
}

/// 2-D mesh from node coordinates; the bottom faces with x-centre < 0 form the patch `run_up`, the others `ymin`.
fn mesh_from_axes(xs: &[f64], ys: &[f64]) -> Mesh {
    let (nx, ny) = (xs.len() - 1, ys.len() - 1);
    let pid = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
    let mut points: Vec<Vec3> = Vec::new();
    for z in [0.0, 2.0 / nx as f64] {
        for &y in ys {
            for &x in xs {
                points.push([x, y, z]);
            }
        }
    }
    let names = ["xmin", "xmax", "ymin", "ymax", "frontAndBack", "run_up"];
    let mut specs: Vec<BoundarySpec> = names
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
                    let slot = if d == 2 && 0.5 * (xs[i] + xs[i + 1]) < 0.0 {
                        5
                    } else {
                        d.min(4)
                    };
                    specs[slot].faces.push(f.clone());
                }
            }
            cells.push(faces);
        }
    }
    specs.retain(|s| !s.faces.is_empty());
    Mesh::from_cell_faces(points, &cells, &specs).unwrap()
}

/// Every 2^level-th node of the TMR axes along (`lx`) and across (`ly`) the plate.
fn tmr_axes(lx: u32, ly: u32) -> (Vec<f64>, Vec<f64>) {
    let axis = |name: &str, level: u32| -> Vec<f64> {
        TMR_AXES
            .lines()
            .skip(1)
            .map(|l| l.split(',').collect::<Vec<_>>())
            .filter(|c| c[0] == name)
            .step_by(1 << level)
            .map(|c| c[2].parse().unwrap())
            .collect()
    };
    (axis("x", lx), axis("y", ly))
}

/// One flat plate: ADR 1167's set-up on a mesh, advanced one iteration at a time.
struct Plate {
    geom: Arc<FvGeometry>,
    flow: SimpleSolver,
    model: SpalartAllmaras,
    iterations: usize,
    du: f64,
    change: f64,
    /// Cells of the largest velocity change and of the largest eddy-viscosity change (only when `watch`).
    du_cell: usize,
    nut_cell: usize,
    watch: bool,
}

impl Plate {
    fn new(xs: &[f64], ys: &[f64], nutilde: ConvScheme) -> Plate {
        let mesh = mesh_from_axes(xs, ys);
        let has_run_up = mesh.patch("run_up").is_some();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
        u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
            .unwrap();
        u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        u.set_bc(&geom, "ymax", Box::new(Symmetry)).unwrap();
        u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
        if has_run_up {
            u.set_bc(&geom, "run_up", Box::new(Symmetry)).unwrap();
        }
        let mut p = ScalarField::uniform("p", &geom, 0.0);
        p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
        let mut st = SimpleSettings::new(NU, Coupling::Simplec);
        st.alpha_u = 0.8;
        st.convection = ConvScheme::LinearUpwind;
        let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
        flow.component_diag_correction = has_run_up;
        let nt_in = 3.0 * NU;
        let mut model = SpalartAllmaras::new(geom.clone(), NU, &["ymin"], nt_in).unwrap();
        model.relax_turb = 0.6;
        model.convection = nutilde;
        model
            .nutilde
            .set_bc(&geom, "xmin", Box::new(FixedValue::scalar(nt_in)))
            .unwrap();
        if has_run_up {
            model.nutilde.set_bc(&geom, "run_up", Box::new(ZeroGradient)).unwrap();
        }
        Plate {
            geom,
            flow,
            model,
            iterations: 0,
            du: f64::INFINITY,
            change: f64::INFINITY,
            du_cell: 0,
            nut_cell: 0,
            watch: false,
        }
    }

    fn level(level: u32, nutilde: ConvScheme) -> Plate {
        let (xs, ys) = tmr_axes(level, level);
        Plate::new(&xs, &ys, nutilde)
    }

    fn converged(&self) -> bool {
        self.change < 1e-6 && self.du < 1e-9
    }

    fn update_model(&mut self) {
        let old = self.watch.then(|| self.model.nut.clone());
        self.change = self.model.update(&self.flow.u, &self.flow.phi);
        if let Some(old) = old {
            let new = &self.model.nut;
            self.nut_cell = argmax((0..old.len()).map(|c| (new[c] - old[c]).abs() / (old[c] + NU)));
        }
    }

    fn update_flow(&mut self) {
        let old = self.watch.then(|| self.flow.u.values.clone());
        self.du = self.flow.iterate().max_du;
        if let Some(old) = old {
            let new = &self.flow.u.values;
            self.du_cell =
                argmax((0..old.len()).map(|c| (0..3).map(|k| (new[c][k] - old[c][k]).abs()).fold(0.0, f64::max)));
        }
    }

    fn step(&mut self) {
        self.update_model();
        self.flow.nu_face = Some(self.model.nu_face());
        self.update_flow();
        self.iterations += 1;
    }

    /// Iterates until ADR 1167's stop, at most `max` iterations.
    fn solve(mut self, max: usize) -> Plate {
        for it in 0..max {
            self.step();
            if !self.du.is_finite() || (it > 200 && self.converged()) {
                break;
            }
        }
        self
    }

    /// (x, Cf, first-cell y+) of the wall cells of the plate, by x.
    fn wall(&self) -> Vec<(f64, f64, f64)> {
        let g = &self.geom;
        let mut out: Vec<(f64, f64, f64)> = self
            .model
            .wall_nut
            .iter()
            .map(|&(f, nutw)| {
                let c = g.mesh.owner()[f];
                let y = g.dn[f - g.n_internal];
                let tau = (NU + nutw) * self.flow.u.values[c][0] / y;
                (g.mesh.cell_centres()[c][0], 2.0 * tau, tau.sqrt() * y / NU)
            })
            .collect();
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// Cf at `x`, linear between wall-cell centres (ADR 0014).
    fn cf(&self, x: f64) -> f64 {
        let w = self.wall();
        let i = w.partition_point(|c| c.0 < x).clamp(1, w.len() - 1);
        let (a, b) = (w[i - 1], w[i]);
        let t = (x - a.0) / (b.0 - a.0);
        a.1 * (1.0 - t) + b.1 * t
    }

    fn report(&self, label: &str, seconds: f64) {
        let n = self.geom.n_cells();
        println!(
            "[{label}] {n} cells, {} iterations, du {:.3e}, dnut {:.3e}, converged {}, {seconds:.0} s",
            self.iterations,
            self.du,
            self.change,
            self.converged()
        );
        for x in [0.4, 0.6, 0.97, 1.0] {
            let c = self.cf(x);
            println!(
                "[{label}]   x {x}: Cf {c:.7e}, power law {:+.3} %, White {:+.3} %",
                100.0 * (c / power(x) - 1.0),
                100.0 * (c / white(x) - 1.0)
            );
        }
        if let Some(&(_, a, b)) = TMR_CODES.iter().find(|r| r.0 == n) {
            let c = self.cf(X_CONV);
            println!(
                "[{label}]   x {X_CONV}: Cf {c:.7e}, CFL3D {:+.3} %, FUN3D {:+.3} % on the same grid",
                100.0 * (c / a - 1.0),
                100.0 * (c / b - 1.0)
            );
        }
    }
}

fn argmax(v: impl Iterator<Item = f64>) -> usize {
    v.enumerate()
        .fold((0, -1.0), |m, (i, x)| if x > m.1 { (i, x) } else { m })
        .0
}

/// Order and Richardson value of coarse, medium, fine (ratio 2); `None` when the sequence is not monotone (ADR 1476).
fn richardson(f: [f64; 3]) -> Option<(f64, f64)> {
    let (e32, e21) = (f[1] - f[0], f[2] - f[1]);
    if !(e32 * e21 > 0.0 && e21.abs() < e32.abs()) {
        return None;
    }
    let p = (e32 / e21).log2();
    Some((p, f[2] + e21 / (2f64.powf(p) - 1.0)))
}

/// Runs the jobs, at most `threads` at a time; the results in the order of the jobs.
fn in_threads<T: Send>(threads: usize, jobs: Vec<Box<dyn FnOnce() -> T + Send>>) -> Vec<T> {
    let n = jobs.len();
    let queue = Mutex::new(jobs.into_iter().enumerate().collect::<Vec<_>>());
    let done = Mutex::new((0..n).map(|_| None).collect::<Vec<Option<T>>>());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let Some((i, job)) = queue.lock().unwrap().pop() else {
                    break;
                };
                let r = job();
                done.lock().unwrap()[i] = Some(r);
            });
        }
    });
    done.into_inner().unwrap().into_iter().map(Option::unwrap).collect()
}

/// The three grids of `levels` (coarse first) and the two sequences with their Richardson values at x = 0.97 and 1.0.
type Sequence = ([f64; 3], Option<(f64, f64)>);
fn study(label: &str, nutilde: ConvScheme) -> (Vec<Plate>, [Sequence; 2]) {
    let jobs: Vec<Box<dyn FnOnce() -> Plate + Send>> = [3u32, 2, 1]
        .into_iter()
        .map(|l| {
            let label = label.to_string();
            Box::new(move || {
                let t = Instant::now();
                let p = Plate::level(l, nutilde).solve(30000);
                p.report(&label, t.elapsed().as_secs_f64());
                p
            }) as Box<dyn FnOnce() -> Plate + Send>
        })
        .collect();
    let runs = in_threads(3, jobs);
    let seq = [0.97, 1.0].map(|x| {
        let f = [runs[0].cf(x), runs[1].cf(x), runs[2].cf(x)];
        let r = richardson(f);
        println!(
            "[{label}] x {x}: {:.7e} {:.7e} {:.7e}, order and Richardson value {r:?}",
            f[0], f[1], f[2]
        );
        if let Some((_, v)) = r {
            println!(
                "[{label}] x {x}: Richardson value {:+.3} % on the power law, {:+.3} % on 2.70565e-3",
                100.0 * (v / power(x) - 1.0),
                100.0 * (v / TMR_SA_CF_097 - 1.0)
            );
        }
        (f, r)
    });
    (runs, seq)
}

/// M1 to M4: every grid converges, the sequences are monotone, the Richardson values are within 5 %.
#[test]
#[ignore = "heavy record of ADR 1476 (52224 cells); F1 and F2 are the fast tests"]
fn m_three_nested_grids_converge() {
    let (runs, [at097, at100]) = study("M", ConvScheme::LinearUpwind);
    let mut bad = Vec::new();
    for r in &runs {
        if !r.converged() {
            bad.push(format!(
                "M1: {} cells, du {:.3e}, dnut {:.3e}",
                r.geom.n_cells(),
                r.du,
                r.change
            ));
        }
    }
    for (id, x, (f, r), reference) in [("M4", 0.97, at097, TMR_SA_CF_097), ("M3", 1.0, at100, power(1.0))] {
        match r {
            None => bad.push(format!("M2: x {x}: {f:?} is not monotone")),
            Some((_, v)) if (v / reference - 1.0).abs() >= 0.05 => {
                bad.push(format!("{id}: {v:.6e} on {reference:.6e}"))
            }
            Some(_) => {}
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// E2 (reported): the same with first-order nuTilde, the scheme of the TMR codes. Asserts nothing about the result.
#[test]
#[ignore = "heavy printed record of ADR 1476, E2"]
fn e2_first_order_nutilde_record() {
    study("E2", ConvScheme::Upwind);
}

/// F1: 3264 and 13056 cells converge, and 13056 cells give the published digits of ADR 1167.
#[test]
fn f1_two_coarser_grids_keep_the_values_of_adr_1167() {
    let run = |l: u32| Box::new(move || Plate::level(l, ConvScheme::LinearUpwind).solve(14000)) as Box<_>;
    let runs: Vec<Plate> = in_threads(2, vec![run(3), run(2)]);
    for r in &runs {
        r.report("F1", 0.0);
        assert!(r.converged(), "{} cells", r.geom.n_cells());
    }
    let fine = &runs[1];
    for (x, reference, percent) in [(0.97, TMR_SA_CF_097, 1.034), (1.0, power(1.0), 3.332)] {
        let d = 100.0 * (fine.cf(x) / reference - 1.0);
        assert!((d - percent).abs() <= 0.001, "x {x}: {d:+.4} %, ADR 1167 {percent:+} %");
    }
}

/// F2 and N1: the formula on known sequences, and no value for a sequence that is not monotone.
#[test]
fn f2_richardson_formula() {
    for order in [1, 2] {
        let f = [4f64, 2.0, 1.0].map(|h| 1.0 + h.powi(order));
        let (p, v) = richardson(f).unwrap();
        assert!(
            (p - f64::from(order)).abs() < 1e-12 && (v - 1.0).abs() < 1e-12,
            "{p} {v}"
        );
    }
    assert_eq!(richardson([2.735235e-3, 2.732871e-3, 2.734063e-3]), None);
}

// ---------------------------------------------------------------- the diagnosis of the 816-cell grid

/// The last iterations of a run: one row an iteration.
#[derive(Default)]
struct Window {
    du: Vec<f64>,
    dnut: Vec<f64>,
    cf: Vec<f64>,
    du_cell: Vec<usize>,
    nut_cell: Vec<usize>,
    above5: Vec<usize>,
    negative: Vec<usize>,
    flips: Vec<usize>,
}

fn range(v: &[f64]) -> (f64, f64) {
    (
        v.iter().copied().fold(f64::INFINITY, f64::min),
        v.iter().copied().fold(0.0, f64::max),
    )
}

/// The most frequent value and its share.
fn mode(v: &[usize]) -> (usize, f64) {
    let mut m = std::collections::BTreeMap::new();
    v.iter().for_each(|c| *m.entry(*c).or_insert(0usize) += 1);
    let (c, n) = m.into_iter().max_by_key(|e| e.1).unwrap();
    (c, n as f64 / v.len() as f64)
}

/// The shift up to 400 at the first maximum above 0.9 of the normalised autocorrelation, with its value.
fn period(v: &[f64]) -> Option<(usize, f64)> {
    let m = v.iter().sum::<f64>() / v.len() as f64;
    let d: Vec<f64> = v.iter().map(|x| x - m).collect();
    let r = |s: usize| {
        let (a, b) = (&d[s..], &d[..d.len() - s]);
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        dot(a, b) / (dot(a, a) * dot(b, b)).sqrt()
    };
    let c: Vec<f64> = (0..=401.min(d.len() / 2)).map(r).collect();
    (1..c.len() - 1)
        .find(|&s| c[s] > 0.9 && (s == 1 || c[s] >= c[s - 1]) && c[s] >= c[s + 1])
        .map(|s| (s, c[s]))
}

/// `n` iterations with every row recorded.
fn watch(p: &mut Plate, n: usize) -> Window {
    p.watch = true;
    let mut w = Window::default();
    for _ in 0..n {
        let phi = p.flow.phi.clone();
        p.step();
        w.du.push(p.du);
        w.dnut.push(p.change);
        w.cf.push(p.cf(0.97));
        w.du_cell.push(p.du_cell);
        w.nut_cell.push(p.nut_cell);
        w.above5.push(p.model.y_plus().iter().filter(|y| **y > 5.0).count());
        w.negative
            .push(p.model.nutilde.values.iter().filter(|x| **x < 0.0).count());
        w.flips
            .push(phi.iter().zip(&p.flow.phi).filter(|(a, b)| **a * **b < 0.0).count());
    }
    p.watch = false;
    w
}

fn describe(label: &str, p: &Plate, w: &Window) {
    let (dc, ds) = mode(&w.du_cell);
    let (nc, ns) = mode(&w.nut_cell);
    let at = |c: usize| {
        let x = p.geom.mesh.cell_centres()[c];
        format!(
            "cell {c} at x {:.4}, y {:.3e}, nut/nu {:.3}, u {:.4}",
            x[0],
            x[1],
            p.model.nut[c] / NU,
            p.flow.u.values[c][0]
        )
    };
    println!(
        "[{label}] window of {}: du {:?}, dnut {:?}, Cf(0.97) {:?}",
        w.du.len(),
        range(&w.du),
        range(&w.dnut),
        range(&w.cf)
    );
    println!("[{label}]   du largest in {} (share {ds:.3})", at(dc));
    println!("[{label}]   dnut largest in {} (share {ns:.3})", at(nc));
    println!(
        "[{label}]   period of du {:?}, of dnut {:?}",
        period(&w.du),
        period(&w.dnut)
    );
    let r = |v: &[usize]| (*v.iter().min().unwrap(), *v.iter().max().unwrap());
    println!(
        "[{label}]   wall cells above y+ 5 {:?}, cells with negative nuTilde {:?}, faces with a changed flux sign {:?}",
        r(&w.above5),
        r(&w.negative),
        r(&w.flips)
    );
    println!("[{label}]   du of the last 12: {:?}", &w.du[w.du.len() - 12..]);
}

/// ADR 1167's P3 on 816 cells with one thing changed.
fn control(id: &str) -> Plate {
    let (xs, ys) = match id {
        "K11" => tmr_axes(3, 4),
        "K12" => tmr_axes(4, 3),
        _ => tmr_axes(4, 4),
    };
    let xs: Vec<f64> = if id == "K6" {
        xs.into_iter().filter(|x| *x >= 0.0).collect()
    } else {
        xs
    };
    let mut p = Plate::new(&xs, &ys, ConvScheme::Upwind);
    match id {
        "K3" => p.flow.settings.convection = ConvScheme::Upwind,
        "K4" => p.model.wall_mode = SaWallMode::Resolved,
        "K5" => p.model.limiter = SLimiter::Min03,
        "K7" => {
            p.flow.settings.momentum_solver.tol_rel = 1e-8;
            p.flow.settings.pressure_solver.tol_rel = 1e-8;
            p.model.solver.tol_rel = 1e-8;
        }
        "K8" => p.flow.settings.alpha_u = 0.5,
        "K9" => p.model.relax_turb = 0.3,
        "K10" => p.model.relax_nut = 0.2,
        _ => {}
    }
    p
}

/// The relaxation and the linear solver settings of the control `id` ("C": those of ADR 1167) on `p`.
fn settings_of(id: &str, p: &mut Plate) {
    let c = control(id);
    p.flow.settings.alpha_u = c.flow.settings.alpha_u;
    p.flow.settings.momentum_solver = c.flow.settings.momentum_solver;
    p.flow.settings.pressure_solver = c.flow.settings.pressure_solver;
    p.model.solver = c.model.solver;
    p.model.relax_turb = c.model.relax_turb;
    p.model.relax_nut = c.model.relax_nut;
}

/// G1 and E1: C, the controls K1 to K12 and the runs R, as registered; asserts the reading of G1.
#[test]
#[ignore = "record of ADR 1476: the diagnosis of the 816-cell limit cycle, some minutes"]
fn g1_diagnosis_of_the_816_cell_limit_cycle() {
    let threads = std::env::var("F1221_THREADS").map_or(2, |v| v.parse().unwrap());
    let ids = ["C", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "K10", "K11", "K12"];
    let jobs: Vec<Box<dyn FnOnce() -> (bool, f64) + Send>> = ids
        .into_iter()
        .map(|id| {
            Box::new(move || {
                let t = Instant::now();
                if id == "C" {
                    let mut p = control(id).solve(13000);
                    let w = watch(&mut p, 1000);
                    p.report(id, t.elapsed().as_secs_f64());
                    describe(id, &p, &w);
                    // K1 and K2: one half of the loop from C's last state
                    let (nut, wall) = (p.model.nu_face(), p.converged());
                    p.flow.nu_face = Some(nut);
                    let mut q = control(id).solve(14000);
                    let mut k1 = (0, f64::INFINITY);
                    while k1.0 < 14000 && k1.1 >= 1e-9 {
                        p.update_flow();
                        k1 = (k1.0 + 1, p.du);
                    }
                    let mut k2 = (0, f64::INFINITY);
                    while k2.0 < 14000 && k2.1 >= 1e-6 {
                        q.update_model();
                        k2 = (k2.0 + 1, q.change);
                    }
                    println!(
                        "[K1] eddy viscosity frozen: {} iterations, du {:.3e}, converged {}",
                        k1.0,
                        k1.1,
                        k1.1 < 1e-9
                    );
                    println!(
                        "[K2] flow frozen: {} iterations, dnut {:.3e}, converged {}",
                        k2.0,
                        k2.1,
                        k2.1 < 1e-6
                    );
                    let share = mode(&w.du_cell).1;
                    return (wall, share);
                }
                let mut p = control(id).solve(14000);
                p.report(id, t.elapsed().as_secs_f64());
                let ok = p.converged();
                if !ok && p.du.is_finite() {
                    let w = watch(&mut p, 1000);
                    describe(id, &p, &w);
                } else if ok && ["K7", "K8", "K9", "K10"].contains(&id) {
                    settings_of("C", &mut p);
                    let mut largest: f64 = 0.0;
                    for _ in 0..13000 {
                        p.step();
                        largest = largest.max(p.du);
                    }
                    let w = watch(&mut p, 1000);
                    println!("[R from {id}] C's settings for 14000 iterations, largest du {largest:.3e}");
                    p.report(&format!("R from {id}"), t.elapsed().as_secs_f64());
                    describe(&format!("R from {id}"), &p, &w);
                }
                (ok, 0.0)
            }) as Box<dyn FnOnce() -> (bool, f64) + Send>
        })
        .collect();
    let out = in_threads(threads, jobs);
    let cured: Vec<&str> = ids
        .iter()
        .zip(&out)
        .skip(1)
        .filter(|(_, o)| o.0)
        .map(|(i, _)| *i)
        .collect();
    println!(
        "[G1] C converged: {}; share of the largest-change cell {:.3}; controls that converge: {cured:?}",
        out[0].0, out[0].1
    );
    if let Some(cure) = ["K10", "K9", "K8", "K7"].into_iter().find(|k| cured.contains(k)) {
        let jobs: Vec<Box<dyn FnOnce() -> Plate + Send>> = [4u32, 3, 2]
            .into_iter()
            .map(|l| {
                Box::new(move || {
                    let mut p = Plate::level(l, ConvScheme::Upwind);
                    settings_of(cure, &mut p);
                    p.solve(14000)
                }) as Box<dyn FnOnce() -> Plate + Send>
            })
            .collect();
        let runs = in_threads(threads, jobs);
        runs.iter().for_each(|r| r.report(&format!("E1 {cure}"), 0.0));
        for x in [0.97, 1.0] {
            let f = [runs[0].cf(x), runs[1].cf(x), runs[2].cf(x)];
            println!(
                "[E1 {cure}] x {x}: {f:?}, order and Richardson value {:?}",
                richardson(f)
            );
        }
    }
    assert!(!out[0].0, "C must end in the cycle of ADR 1167");
    assert!(out[0].1 >= 0.5, "no single cell holds the largest change");
    assert!(!cured.is_empty(), "no control converges");
}
