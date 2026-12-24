//! ADR 1484 (F-1384): the destruction term of the Spalart-Allmaras model linearised with the derivative of `fw`
//! (`SaDestruction::Newton`), against the lagged form: the derivative itself, the positive diagonal, one implicit time step, and
//! the NASA TMR flat plate, whose 816-cell grid cycles with the lagged form (ADR 1476).
//!
//! The mesh builder and the settings of the plate are copied from `flat_plate_sa_f1221_mesh_study.rs`. Every limit is registered in
//! ADR 1484. `cargo test --release -p rcfd-turb --test sa_destruction_newton_f1384 -- --ignored --nocapture`

use rcfd_core::vec3::Vec3;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::simple::{Coupling, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, Symmetry, VectorField, ZeroGradient};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::sa::sa_destruction_newton;
use rcfd_turb::{sa_s_fw, SLimiter, SaCoefficients, SaDestruction, SpalartAllmaras};
use std::sync::Arc;

const NU: f64 = 2.0e-7;
const TMR_AXES: &str = include_str!("../../../validation-data/reference/w34c_tmr_flatplate_545x385_axes.csv");
const UPWIND: ConvScheme = ConvScheme::Upwind;
const SECOND: ConvScheme = ConvScheme::LinearUpwind;
const LIMITERS: [SLimiter; 3] = [SLimiter::Allmaras, SLimiter::Min03, SLimiter::Positive];

/// C2, C4, C9: the same discrete problem by two routes (docs/process/tolerances.md).
const SAME: f64 = 1e-8;
/// C3: iterations of `Newton` over `Lagged`.
const FACTOR: f64 = 1.5;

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

/// The plate of ADR 1476 at grid level `level` (4: 816 cells, 3: 3264, 2: 13056).
struct Plate {
    geom: Arc<FvGeometry>,
    flow: SimpleSolver,
    model: SpalartAllmaras,
    iterations: usize,
    du: f64,
    change: f64,
}

impl Plate {
    fn new(level: u32, scheme: ConvScheme, destruction: SaDestruction, relax_turb: f64) -> Plate {
        let (xs, ys) = tmr_axes(level, level);
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh_from_axes(&xs, &ys))).unwrap());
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
        model.relax_turb = relax_turb;
        model.convection = scheme;
        model.destruction = destruction;
        model
            .nutilde
            .set_bc(&geom, "xmin", Box::new(FixedValue::scalar(nt_in)))
            .unwrap();
        model.nutilde.set_bc(&geom, "run_up", Box::new(ZeroGradient)).unwrap();
        Plate {
            geom,
            flow,
            model,
            iterations: 0,
            du: f64::INFINITY,
            change: f64::INFINITY,
        }
    }

    fn converged(&self) -> bool {
        self.change < 1e-6 && self.du < 1e-9
    }

    /// Iterates until `du` and `change` are below the two limits (not before iteration 200), at most `max` iterations.
    fn run(&mut self, max: usize, du: f64, change: f64) {
        for _ in 0..max {
            self.change = self.model.update(&self.flow.u, &self.flow.phi);
            self.flow.nu_face = Some(self.model.nu_face());
            self.du = self.flow.iterate().max_du;
            self.iterations += 1;
            if !self.du.is_finite() || (self.iterations > 201 && self.du < du && self.change < change) {
                break;
            }
        }
    }

    /// Cf at `x`, linear between wall-cell centres (ADR 0014).
    fn cf(&self, x: f64) -> f64 {
        let g = &self.geom;
        let mut w: Vec<(f64, f64)> = self
            .model
            .wall_nut
            .iter()
            .map(|&(f, nutw)| {
                let c = g.mesh.owner()[f];
                let y = g.dn[f - g.n_internal];
                let tau = (NU + nutw) * self.flow.u.values[c][0] / y;
                (g.mesh.cell_centres()[c][0], 2.0 * tau)
            })
            .collect();
        w.sort_by(|a, b| a.0.total_cmp(&b.0));
        let i = w.partition_point(|c| c.0 < x).clamp(1, w.len() - 1);
        let (a, b) = (w[i - 1], w[i]);
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
    }
}

/// Runs `newton` at relaxation 0.6 and `lagged` at `lagged_relax` to the stop of ADR 1476, then on for `further` iterations at most. Returns the two
/// iteration counts at the first stop and the largest relative difference of Cf at the end.
fn pair(level: u32, scheme: ConvScheme, lagged_relax: f64, further: usize) -> (usize, usize, f64) {
    let run = |destruction, relax| {
        let mut p = Plate::new(level, scheme, destruction, relax);
        p.run(14000, 1e-9, 1e-6);
        let label = format!("{} cells, {scheme:?}, {destruction:?} at {relax}", p.geom.n_cells());
        println!(
            "[{label}] {} iterations, du {:.2e}, dnut {:.2e}, Cf(0.97) {:.7e}, Cf(1) {:.7e}",
            p.iterations,
            p.du,
            p.change,
            p.cf(0.97),
            p.cf(1.0)
        );
        assert!(p.converged(), "{label}: not converged");
        let n = p.iterations;
        p.model.solver.tol_abs = 1e-24;
        p.run(further, 1e-13, 1e-11);
        println!(
            "[{label}] went on to {}: du {:.2e}, dnut {:.2e}, Cf(0.97) {:.12e}",
            p.iterations,
            p.du,
            p.change,
            p.cf(0.97)
        );
        (n, p)
    };
    let (new, old) = std::thread::scope(|s| {
        let a = s.spawn(|| run(SaDestruction::Newton, 0.6));
        let b = s.spawn(|| run(SaDestruction::Lagged, lagged_relax));
        (a.join().unwrap(), b.join().unwrap())
    });
    let worst = [0.4, 0.6, 0.97, 1.0]
        .map(|x| (new.1.cf(x) / old.1.cf(x) - 1.0).abs())
        .into_iter()
        .fold(0.0, f64::max);
    println!(
        "[pair] iterations {} on {}: {:.3}; largest difference of Cf {worst:.2e}",
        new.0,
        old.0,
        new.0 as f64 / old.0 as f64
    );
    (new.0, old.0, worst)
}

/// C1 and C2: the grid that cycles converges with `Newton` at the relaxation 0.6, to the solution that `Lagged` finds at 0.3.
#[test]
fn c1_c2_the_816_cell_grid_converges_to_the_stable_solution() {
    let (_, _, d) = pair(4, UPWIND, 0.3, 5000);
    assert!(d <= SAME, "C2: {d:.3e}");
    let mut p = Plate::new(4, SECOND, SaDestruction::Newton, 0.6);
    p.run(14000, 1e-9, 1e-6);
    println!(
        "[816 cells, second order, Newton] {} iterations, du {:.2e}",
        p.iterations, p.du
    );
    assert!(p.converged(), "C1 with linear-upwind nuTilde");
}

/// N1: `Lagged` cycles on the same grid with the same settings.
#[test]
fn n1_the_lagged_form_cycles() {
    let mut p = Plate::new(4, UPWIND, SaDestruction::Lagged, 0.6);
    p.run(3000, 1e-9, 1e-6);
    println!("[816 cells, Lagged] du {:.3e}, dnut {:.3e}", p.du, p.change);
    assert!(p.iterations == 3000 && p.du > 1e-5 && p.change > 1e-3);
}

fn c3_c4(level: u32, scheme: ConvScheme, further: usize) {
    let (new, old, d) = pair(level, scheme, 0.6, further);
    let mut bad = Vec::new();
    if new as f64 > FACTOR * old as f64 {
        bad.push(format!("C3: {new} iterations on {old}"));
    }
    if d > SAME {
        bad.push(format!("C4: {d:.3e}"));
    }
    assert!(bad.is_empty(), "{bad:?}");
}

/// C3 and C4 on 3264 cells, first order: the fast one.
#[test]
fn c3_c4_3264_cells_first_order() {
    c3_c4(3, UPWIND, 5000);
}

#[test]
#[ignore = "heavy record of ADR 1484, C3 and C4; the first-order pair is the fast test"]
fn c3_c4_3264_cells_second_order() {
    c3_c4(3, SECOND, 40000);
}

#[test]
#[ignore = "heavy record of ADR 1484, C3 and C4 (13056 cells)"]
fn c3_c4_13056_cells_first_order() {
    c3_c4(2, UPWIND, 40000);
}

#[test]
#[ignore = "heavy record of ADR 1484, C3 and C4 (13056 cells)"]
fn c3_c4_13056_cells_second_order() {
    c3_c4(2, SECOND, 40000);
}

/// The points of C5 and C6: (nuT, vorticity, length) for the viscosity `NU`.
fn points() -> Vec<(f64, f64, f64)> {
    let mut out = Vec::new();
    for i in 0..=140 {
        let chi = 10f64.powf(-3.0 + 0.05 * f64::from(i));
        for j in 0..=90 {
            let s = if j == 0 {
                0.0
            } else {
                10f64.powf(-3.0 + 0.1 * f64::from(j))
            };
            for d in [1e-5, 1e-2] {
                out.push((chi * NU, s * NU / (d * d), d));
            }
        }
    }
    out
}

/// C5: the addition is finite and never negative, and the lagged part is never negative; with the default coefficients and with
/// `cw3` at the top of its range, where the limit has to act (amendment 1).
#[test]
fn c5_the_diagonal_stays_positive() {
    let default = SaCoefficients::default();
    let clipped = [default, SaCoefficients { cw3: 10.0, ..default }].map(|cf| {
        let mut clipped = 0;
        for limiter in LIMITERS {
            for (x, omega, d) in points() {
                let e = sa_destruction_newton(x, omega, d, NU, &cf, limiter);
                let lagged = cf.cw1() * sa_s_fw(x, omega, d, NU, &cf, limiter).1 * x / (d * d);
                assert!(
                    e.is_finite() && e >= 0.0 && lagged >= 0.0,
                    "{limiter:?} {x} {omega} {d}: {e} {lagged}"
                );
                clipped += usize::from(e == 0.0);
            }
            assert_eq!(sa_destruction_newton(0.0, 1.0, 1e-3, NU, &cf, limiter), 0.0);
        }
        clipped
    });
    println!("C5: the limit acts at {clipped:?} points (default, cw3 = 10)");
    assert!(clipped[1] > 0, "the limit is not exercised");
}

/// C6: the addition is `max(0, dD/dx - D/x)` with `dD/dx` from central differences of the model's own `D`.
#[test]
fn c6_the_derivative_is_that_of_the_model() {
    let cf = SaCoefficients::default();
    let (mut worst, mut used, mut skipped) = (0f64, 0, 0);
    for limiter in LIMITERS {
        for (x, omega, d) in points() {
            let part = |x: f64| {
                let (st, fw) = sa_s_fw(x, omega, d, NU, &cf, limiter);
                let kd2 = (cf.kappa * d).powi(2);
                let capped = st <= 0.0 || x / (st * kd2) >= 10.0;
                let held = limiter == SLimiter::Min03 && st == 0.3 * omega;
                (cf.cw1() * fw * (x / d).powi(2), (capped, held))
            };
            let h = 1e-5 * x;
            let ((a, ka), (b, kb), (c, kc)) = (part(x - h), part(x), part(x + h));
            if ka != kb || kb != kc {
                skipped += 1;
                continue;
            }
            let fd = ((c - a) / (2.0 * h) - b / x).max(0.0);
            let e = sa_destruction_newton(x, omega, d, NU, &cf, limiter);
            worst = worst.max((e - fd).abs() / (b / x).max(fd));
            used += 1;
        }
    }
    println!("C6: largest relative difference {worst:.2e} at {used} points, {skipped} on a kink left out");
    assert!(worst <= 1e-6 && used > 50 * skipped);
}

/// C9: the sweeps of one implicit time step reach the same nuTilde with both forms.
#[test]
fn c9_one_time_step_has_the_same_solution() {
    let run = |destruction| {
        let line = |n: usize, l: f64| (0..=n).map(|i| l * i as f64 / n as f64).collect::<Vec<_>>();
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh_from_axes(&line(8, 1.0), &line(12, 0.01)))).unwrap());
        let mut u = VectorField::uniform("U", &geom, [0.0; 3]);
        for (v, c) in u.values.iter_mut().zip(geom.mesh.cell_centres()) {
            v[0] = (c[1] / 0.01).powf(1.0 / 7.0);
        }
        u.set_bc(&geom, "ymin", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        for patch in ["xmin", "xmax", "ymax"] {
            u.set_bc(&geom, patch, Box::new(ZeroGradient)).unwrap();
        }
        let phi = vec![0.0; geom.mesh.owner().len()];
        let mut m = SpalartAllmaras::new(geom.clone(), NU, &["ymin"], 50.0 * NU).unwrap();
        m.destruction = destruction;
        m.solver.tol_abs = 1e-30;
        m.solver.tol_rel = 1e-12;
        m.begin_time_step(1e-3, TimeScheme::ImplicitEuler);
        let mut first = Vec::new();
        for k in 0..60 {
            m.update(&u, &phi);
            if k == 0 {
                first = m.nutilde.values.clone();
            }
        }
        (first, m.nutilde.values.clone())
    };
    let (new, old) = (run(SaDestruction::Newton), run(SaDestruction::Lagged));
    let diff = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| (a / b - 1.0).abs()).fold(0.0, f64::max);
    println!(
        "C9: after one sweep {:.2e}, after 60 sweeps {:.2e}; the step itself {:.2e}",
        diff(&new.0, &old.0),
        diff(&new.1, &old.1),
        old.1.iter().map(|v| (v / (50.0 * NU) - 1.0).abs()).fold(0.0, f64::max)
    );
    assert!(diff(&new.0, &old.0) > SAME, "the two forms do not differ");
    assert!(diff(&new.1, &old.1) <= SAME);
}
