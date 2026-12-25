//! ADR 1541 (F-1420): the wall switch `Blend` of the Spalart-Allmaras wall mode `Auto` passes continuously from the transport
//! equation to the value of Spalding's law over y+ 5 to 30, where the default `Step` jumps at 5 (ADR 1530). Every limit is
//! registered in ADR 1541.
//!
//! The channel is that of `sa_wall_switch_f1396.rs`, the plate that of `flat_plate_sa_f1221_mesh_study.rs`; both files are
//! unchanged. The plate is an ignored record:
//! `cargo test --release -p rcfd-turb --test sa_wall_blend_f1420 -- --ignored --nocapture`

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::wall::SpaldingLaw;
use rcfd_turb::{sa_blend_weight, SaDestruction, SaWallSwitch, SpalartAllmaras};
use std::sync::{Arc, Mutex};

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

/// One settled channel.
struct Run {
    y_plus: f64,
    switch: SaWallSwitch,
    destruction: SaDestruction,
    relax: f64,
}

impl Run {
    fn new(y_plus: f64, switch: SaWallSwitch) -> Run {
        Run {
            y_plus,
            switch,
            destruction: SaDestruction::Newton,
            relax: 0.7,
        }
    }

    /// nuTilde of every cell once its change is below 1e-10 (ADR 1530, amendment 1).
    fn field(&self) -> Vec<f64> {
        let geom = Arc::new(FvGeometry::new(Arc::new(channel())).unwrap());
        let y1 = 0.5 * HEIGHT / N.1 as f64;
        let u1 = self.y_plus * NU / y1 * SpaldingLaw::default().u_plus(self.y_plus);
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
        m.wall_switch = self.switch;
        m.destruction = self.destruction;
        m.relax_turb = self.relax;
        m.solver.tol_abs = 1e-30;
        m.solver.tol_rel = 1e-12;
        let mut change = f64::INFINITY;
        for _ in 0..5000 {
            let old = m.nutilde.values.clone();
            m.update(&u, &phi);
            change = (m.nutilde.values.iter().zip(&old))
                .map(|(a, b)| ((a - b) / b).abs())
                .fold(0.0, f64::max);
            if change < 1e-10 {
                break;
            }
        }
        let largest = m.nutilde.values.iter().fold(0f64, |a, &b| a.max(b)) / NU;
        assert!(change < 1e-10, "y+ {}: not settled, change {change:.3e}", self.y_plus);
        assert!(largest < 1e5, "y+ {}: nuTilde/nu up to {largest:.3e}", self.y_plus);
        m.nutilde.values
    }

    /// nuTilde/nu of the wall cell in the middle of the channel.
    fn wall_cell(&self) -> f64 {
        self.field()[N.0 / 2] / NU
    }
}

/// ln nuTilde of the wall cell at `y_plus` (the mean of a pair) and the change over the pair.
fn pair(y_plus: f64, switch: SaWallSwitch) -> (f64, f64) {
    let [a, b] = [1.0 - EPS, 1.0 + EPS].map(|f| Run::new(y_plus * f, switch).wall_cell().ln());
    (0.5 * (a + b), b - a)
}

/// The part of the change of ln nuTilde between two points that the slopes of their pairs do not explain.
fn hidden(a: (f64, (f64, f64)), b: (f64, (f64, f64))) -> f64 {
    let slope = |p: (f64, f64)| p.1 / (2.0 * EPS);
    (b.1 .0 - a.1 .0 - 0.5 * (slope(a.1) + slope(b.1)) * (b.0 / a.0).ln()).abs()
}

/// The largest unexplained change between two points, after an interval with more than 0.02 has been halved, at most `depth`
/// times (ADR 1541, amendment 2): a kink fades, a step stays.
fn hidden_step(a: (f64, (f64, f64)), b: (f64, (f64, f64)), switch: SaWallSwitch, depth: u32) -> f64 {
    let gap = hidden(a, b);
    if gap <= 0.02 || depth == 0 {
        return gap;
    }
    let y = (a.0 * b.0).sqrt();
    let m = (y, pair(y, switch));
    hidden_step(a, m, switch, depth - 1).max(hidden_step(m, b, switch, depth - 1))
}

/// The points of the scan: 120 intervals of equal ratio from 1 to 30, and 5.
fn points() -> Vec<f64> {
    let mut p: Vec<f64> = (0..=120).map(|i| 30f64.powf(i as f64 / 120.0)).collect();
    p.push(5.0);
    p.sort_by(f64::total_cmp);
    p
}

/// C1 and C2: no step at any y+ of the scan, and none hidden between two of them.
#[test]
fn c1_c2_no_step_from_y_plus_1_to_30() {
    let scan: Vec<(f64, (f64, f64))> = points()
        .into_iter()
        .map(|y| (y, pair(y, SaWallSwitch::Blend)))
        .collect();
    for s in scan.iter().step_by(8) {
        println!("y+ {:.3}: nuTilde/nu {:.6}, pair {:.3e}", s.0, s.1 .0.exp(), s.1 .1);
    }
    let worst = scan
        .iter()
        .map(|s| (s.1 .1.exp_m1().abs(), s.0))
        .fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
    let gap = scan
        .windows(2)
        .map(|w| (hidden_step(w[0], w[1], SaWallSwitch::Blend, 10), w[0].0))
        .fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
    println!("C1: largest change over a pair {:.3e} at y+ {:.4}", worst.0, worst.1);
    println!("C2: largest unexplained change {:.3e} above y+ {:.4}", gap.0, gap.1);
    assert!(worst.0 <= 1e-4, "C1: {worst:?}");
    assert!(gap.0 <= 0.02, "C2: {gap:?}");
}

/// The first measure of C2, without halving: 0.129 in the interval that ends at the kink at y+ 30.
#[test]
#[ignore = "ADR 1541 known miss: the first measure of C2, corrected by amendment 2"]
fn c2_first_measure_known_miss() {
    let all = points();
    let [a, b] = [all[all.len() - 2], all[all.len() - 1]].map(|y| (y, pair(y, SaWallSwitch::Blend)));
    let gap = hidden(a, b);
    assert!(gap <= 0.02, "C2, first measure: {gap:.3e} from y+ {:.3}", a.0);
}

/// N1: both measures see the step of the default at y+ 5.
#[test]
fn n1_the_default_has_a_step() {
    let all = points();
    let i = all.iter().position(|&y| y > 5.0).unwrap();
    let (a, b) = (all[i - 2], all[i]);
    let at5 = pair(5.0, SaWallSwitch::Step).1.exp_m1().abs();
    let of = |y| (y, pair(y, SaWallSwitch::Step));
    let gap = hidden_step(of(a), of(b), SaWallSwitch::Step, 10);
    println!("N1: over the pair at 5 {at5:.3e}, unexplained from {a:.4} to {b:.4} {gap:.3e}");
    assert!(at5 >= 0.1 && gap >= 0.1, "{at5} {gap}");
}

/// C3: outside the band every bit is that of the default.
#[test]
fn c3_outside_the_band_nothing_changes() {
    for y in [1.0, 3.0, 4.99, 30.01, 40.0] {
        let [a, b] = [SaWallSwitch::Step, SaWallSwitch::Blend]
            .map(|s| Run::new(y, s).field().iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        assert!(a == b, "y+ {y}");
    }
}

/// C4: the settled value depends neither on the linearisation of the destruction nor on the relaxation.
#[test]
fn c4_one_solution() {
    for y in [6.0, 10.0, 20.0] {
        let base = Run::new(y, SaWallSwitch::Blend).wall_cell();
        for (destruction, relax) in [
            (SaDestruction::Newton, 0.35),
            (SaDestruction::Lagged, 0.7),
            (SaDestruction::Lagged, 0.35),
        ] {
            let mut r = Run::new(y, SaWallSwitch::Blend);
            (r.destruction, r.relax) = (destruction, relax);
            let d = (r.wall_cell() / base - 1.0).abs();
            println!("C4: y+ {y}, {destruction:?}, relaxation {relax}: {d:.2e}");
            assert!(d <= 1e-8, "C4: y+ {y}, {destruction:?}, {relax}: {d:.3e}");
        }
    }
}

/// C5: the weight at the ends, between them, and where the law gives half of the stress to the turbulence.
#[test]
fn c5_the_weight() {
    let law = SpaldingLaw::default();
    let w = |y: f64| sa_blend_weight(&law, y, 5.0);
    assert_eq!((w(1.0), w(5.0), w(30.0), w(100.0)), (0.0, 0.0, 1.0, 1.0));
    let mut last = 0.0;
    for i in 1..=2500 {
        let v = w(5.0 + 0.01 * f64::from(i));
        assert!(v > last && v <= 1.0, "{i}: {v} after {last}");
        last = v;
    }
    // u+ from dy+/du+ = d, and from y+ = y, by bisection on the law's own formulas
    let root = |f: &dyn Fn(f64) -> f64| {
        let (mut a, mut b) = (0.0, 40.0);
        for _ in 0..200 {
            let m = 0.5 * (a + b);
            if f(m) < 0.0 {
                a = m
            } else {
                b = m
            }
        }
        a
    };
    let share = |y: f64| 1.0 - 1.0 / law.dy_du(root(&|u| law.y_plus(u) - y));
    let half = law.y_plus(root(&|u| law.dy_du(u) - 2.0));
    let want = (0.5 - share(5.0)) / (share(30.0) - share(5.0));
    println!(
        "C5: half of the stress at y+ {half:.6}, weight {:.12} against {want:.12}",
        w(half)
    );
    assert!((half - 10.333).abs() < 1e-3 && (w(half) - want).abs() <= 1e-9);
}

// ---------------------------------------------------------------- P1: the flat plate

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

/// Cf of the SA model at x = 0.97: CFL3D (ADR 0014), and rcfd on the TMR grid of 13056 cells (ADR 1476, M2).
const TMR_CF: f64 = 2.70565e-3;
const FINE_CF: f64 = 2.733625e-3;
const TMR_AXES: &str = include_str!("../../../validation-data/reference/w34c_tmr_flatplate_545x385_axes.csv");

/// Nodes across the plate: first cell centre at `y_plus` (x = 0.97, friction of `TMR_CF`), constant growth near 1.15 up to 1.
fn heights(y_plus: f64) -> Vec<f64> {
    let h = 2.0 * y_plus * NU / (0.5 * TMR_CF).sqrt();
    let n = ((1.0 + 0.15 / h).ln() / 1.15f64.ln()).ceil() as i32;
    let top = |r: f64| h * (r.powi(n) - 1.0) / (r - 1.0);
    let (mut a, mut b) = (1.0 + 1e-6, 1.15 + 1e-6);
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if top(m) < 1.0 {
            a = m
        } else {
            b = m
        }
    }
    (0..=n).map(|i| h * (a.powi(i) - 1.0) / (a - 1.0)).collect()
}

/// First-cell y+ aimed at, setting, Cf(0.97).
type Plate = (f64, SaWallSwitch, f64);

/// The plate of ADR 1476 with first cells at `y_plus`; one printed line.
fn plate(y_plus: f64, switch: SaWallSwitch) -> Plate {
    let xs: Vec<f64> = TMR_AXES
        .lines()
        .skip(1)
        .map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|c| c[0] == "x")
        .step_by(4)
        .map(|c| c[2].parse().unwrap())
        .collect();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh_from_axes(&xs, &heights(y_plus)))).unwrap());
    let mut u = VectorField::uniform("U", &geom, [1.0, 0.0, 0.0]);
    u.set_bc(&geom, "xmin", Box::new(FixedValue::vector([1.0, 0.0, 0.0])))
        .unwrap();
    u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(&geom, "ymax", Box::new(Symmetry)).unwrap();
    u.set_bc(&geom, "xmax", Box::new(ZeroGradient)).unwrap();
    u.set_bc(&geom, "run_up", Box::new(Symmetry)).unwrap();
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let mut st = SimpleSettings::new(NU, Coupling::Simplec);
    st.alpha_u = 0.8;
    st.convection = ConvScheme::LinearUpwind;
    let mut flow = SimpleSolver::new(geom.clone(), u, p, st);
    flow.component_diag_correction = true;
    let nt_in = 3.0 * NU;
    let mut model = SpalartAllmaras::new(geom.clone(), NU, &["ymin"], nt_in).unwrap();
    model.relax_turb = 0.6;
    model.convection = ConvScheme::LinearUpwind;
    model.destruction = SaDestruction::Newton;
    model.wall_switch = switch;
    let inflow = Box::new(FixedValue::scalar(nt_in));
    model.nutilde.set_bc(&geom, "xmin", inflow).unwrap();
    model.nutilde.set_bc(&geom, "run_up", Box::new(ZeroGradient)).unwrap();
    let (mut du, mut change, mut it) = (f64::INFINITY, f64::INFINITY, 0);
    let ended = |it: usize, du: f64, change: f64| it > 201 && du < 1e-9 && change < 1e-6;
    while it < 14000 && !ended(it, du, change) {
        change = model.update(&flow.u, &flow.phi);
        flow.nu_face = Some(model.nu_face());
        du = flow.iterate().max_du;
        assert!(du.is_finite(), "y+ {y_plus} {switch:?}: diverged at {it}");
        it += 1;
    }
    let mut wall: Vec<(f64, f64, f64)> = model
        .wall_nut
        .iter()
        .map(|&(f, nutw)| {
            let c = geom.mesh.owner()[f];
            let y = geom.dn[f - geom.n_internal];
            let tau = (NU + nutw) * flow.u.values[c][0] / y;
            (geom.mesh.cell_centres()[c][0], 2.0 * tau, tau.sqrt() * y / NU)
        })
        .collect();
    wall.sort_by(|a, b| a.0.total_cmp(&b.0));
    let i = wall.partition_point(|c| c.0 < 0.97);
    let (a, b) = (wall[i - 1], wall[i]);
    let t = (0.97 - a.0) / (b.0 - a.0);
    let (cf, yp) = (a.1 * (1.0 - t) + b.1 * t, a.2 * (1.0 - t) + b.2 * t);
    println!(
        "[P1] target y+ {y_plus} {switch:?}: {} cells, {it} iterations, converged {}, du {du:.2e}, dnut {change:.2e}, \
         y+(0.97) {yp:.3}, Cf(0.97) {cf:.6e}, {:+.2} % on CFL3D, {:+.2} % on the 13056-cell grid",
        geom.n_cells(),
        ended(it, du, change),
        100.0 * (cf / TMR_CF - 1.0),
        100.0 * (cf / FINE_CF - 1.0)
    );
    (y_plus, switch, cf)
}

/// P1 (reported): the friction with both settings, first cells at y+ 1 to 30.
#[test]
#[ignore = "heavy printed record of ADR 1541, P1: 26 plates"]
fn p1_plate_with_both_settings() {
    let targets = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 20.0, 25.0, 30.0];
    let mut jobs: Vec<Box<dyn FnOnce() -> Plate + Send>> = Vec::new();
    for y in targets {
        for s in [SaWallSwitch::Step, SaWallSwitch::Blend] {
            jobs.push(Box::new(move || plate(y, s)));
        }
    }
    let runs = in_threads(4, jobs);
    for r in runs.chunks(2) {
        let [a, b] = [r[0].2, r[1].2].map(|cf| 100.0 * (cf / TMR_CF - 1.0));
        let d = b.abs() - a.abs();
        let word = if d > 0.5 {
            "worse"
        } else if d < -0.5 {
            "better"
        } else {
            "equal"
        };
        println!(
            "[P1] y+ {:>4}: step {a:+.2} %, blend {b:+.2} %: blend is {word}",
            r[0].0
        );
        assert!(a.is_finite() && b.is_finite());
    }
}
