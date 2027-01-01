//! F-1607 (ADR 1692): with the row sum in the Schur matrix of its preconditioner the coupled solver settles on one row of tall cells,
//! where it blows up today, and its flow is that of the segregated solver (one row, a cavity with inertia, a channel with a given
//! turbulent eddy viscosity). Each check prints what it measured.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver, SchurDiagonal};
use rcfd_fv::simple::{Coupling, IterationInfo, SimpleSettings, SimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use std::sync::Arc;

const TODAY: SchurDiagonal = SchurDiagonal::Diagonal;
const KEY: SchurDiagonal = SchurDiagonal::RowSum;

/// A flow in a box: mesh, viscosity and boundary values, for either solver.
#[derive(Clone)]
struct Flow {
    g: Arc<FvGeometry>,
    u: VectorField,
    p: ScalarField,
    nu: f64,
    eddy: Option<Vec<f64>>,
    scheme: ConvScheme,
}

/// A closed box of `size` with `cells`, the lower and the upper side moving.
fn closed(cells: [usize; 2], size: [f64; 2], stretch: Grading, nu: f64, sides: [f64; 2], scheme: ConvScheme) -> Flow {
    let grading = [stretch, Grading::Uniform];
    let mesh = box_2d_graded(cells[0], cells[1], size[0], size[1], grading, false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    for (side, speed) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", sides[0]), ("ymax", sides[1])] {
        u.set_bc(&g, side, Box::new(FixedValue::vector([speed, 0.0, 0.0])))
            .unwrap();
    }
    let (p, eddy) = (ScalarField::uniform("p", &g, 0.0), None);
    Flow {
        g,
        u,
        p,
        nu,
        eddy,
        scheme,
    }
}

/// One row of cells `aspect` times as high as long, 1 m long, the upper side at 1 m/s.
fn row(cells: usize, aspect: f64, nu: f64) -> Flow {
    let size = [1.0, aspect / cells as f64];
    closed([cells, 1], size, Grading::Uniform, nu, [0.0, 1.0], ConvScheme::Central)
}

/// Case C.
fn cavity() -> Flow {
    let scheme = ConvScheme::LinearUpwind;
    closed([32, 32], [1.0, 1.0], Grading::Uniform, 1.0 / 400.0, [0.0, 1.0], scheme)
}

/// Case D: the mean flow of a turbulent channel with the eddy viscosity of the logarithmic law.
fn channel() -> Flow {
    let grading = [Grading::Uniform, Grading::Symmetric(20.0)];
    let mesh = box_2d_graded(40, 32, 4.0, 1.0, grading, false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    let mut p = ScalarField::uniform("p", &g, 0.0);
    for (side, speed) in [("xmin", 1.0), ("ymin", 0.0), ("ymax", 0.0)] {
        u.set_bc(&g, side, Box::new(FixedValue::vector([speed, 0.0, 0.0])))
            .unwrap();
    }
    u.set_bc(&g, "xmax", Box::new(ZeroGradient)).unwrap();
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let nu = 5e-5;
    let at = |x: &Vec3| {
        let d = x[1].min(1.0 - x[1]).max(0.0);
        nu + 0.41 * 0.05 * d * (1.0 - d)
    };
    let eddy = Some(g.mesh.face_centres().iter().map(at).collect());
    let scheme = ConvScheme::LinearUpwind;
    Flow {
        g,
        u,
        p,
        nu,
        eddy,
        scheme,
    }
}

fn coupled(f: &Flow, alpha: f64, schur: SchurDiagonal, linear: Option<f64>) -> CoupledSolver {
    let f = f.clone();
    let mut s = CoupledSettings::new(f.nu);
    s.convection = f.scheme;
    s.alpha_u = alpha;
    s.schur = schur;
    s.linear.tol_rel = linear.unwrap_or(s.linear.tol_rel);
    let mut s = CoupledSolver::new(f.g, f.u, f.p, s).unwrap();
    s.nu_face = f.eddy;
    s
}

fn after(mut s: CoupledSolver, n: usize) -> CoupledSolver {
    for _ in 0..n {
        s.iterate();
    }
    s
}

/// Runs `step` until ten changes in a row are at most 1e-12 m/s, or `cap` times; whether it got there.
fn settle(cap: usize, mut step: impl FnMut() -> IterationInfo) -> bool {
    let mut quiet = 0;
    (0..cap).any(|_| {
        quiet = if step().max_du <= 1e-12 { quiet + 1 } else { 0 };
        quiet == 10
    })
}

fn settled(f: &Flow, schur: SchurDiagonal) -> (CoupledSolver, bool) {
    let mut s = coupled(f, 0.9, schur, None);
    let still = settle(5000, || s.iterate());
    (s, still)
}

fn segregated(f: &Flow, alpha: f64) -> (SimpleSolver, bool) {
    let f = f.clone();
    let mut s = SimpleSettings::new(f.nu, Coupling::Simple);
    s.convection = f.scheme;
    (s.alpha_u, s.alpha_p) = (alpha, 0.1);
    let mut s = SimpleSolver::new(f.g, f.u, f.p, s);
    s.nu_face = f.eddy;
    let still = settle(40000, || s.iterate());
    (s, still)
}

/// The largest of the values; infinite if one is no number.
fn top(all: impl Iterator<Item = f64>) -> f64 {
    all.fold(0.0, |m: f64, d| if d.is_nan() { f64::INFINITY } else { d.max(m) })
}

/// The largest difference of the velocity.
fn apart(s: &CoupledSolver, r: &CoupledSolver) -> f64 {
    let both = s.u.values.iter().zip(&r.u.values);
    top(both.map(|(a, b)| vec3::norm(vec3::sub(*a, *b))))
}

/// The measure `m` of ADR 1097 over the first `parts` components of the velocity and `p - mean(p)`.
fn measure(s: &CoupledSolver, r: &SimpleSolver, parts: usize) -> f64 {
    let centred = |p: &[f64]| {
        let mean = p.iter().sum::<f64>() / p.len() as f64;
        p.iter().map(|x| x - mean).collect::<Vec<_>>()
    };
    let far = |a: &[f64], b: &[f64]| {
        let gap = top(a.iter().zip(b).map(|(a, b)| (a - b).abs()));
        gap / top(b.iter().map(|b| b.abs()))
    };
    let part = |u: &[Vec3], k: usize| u.iter().map(|v| v[k]).collect::<Vec<_>>();
    let speeds = (0..parts).map(|k| far(&part(&s.u.values, k), &part(&r.u.values, k)));
    top(speeds.chain([far(&centred(&s.p.values), &centred(&r.p.values))]))
}

/// Outer iterations until the change stays at most 1e-8 m/s, and the GMRES steps up to there; `None` if it does not.
fn cost(s: &CoupledSolver) -> Option<(usize, usize)> {
    let n = s.history.iter().rposition(|i| i.max_du.is_nan() || i.max_du > 1e-8)? + 2;
    (n <= s.history.len()).then(|| (n, s.history[..n].iter().map(|i| i.p_iters).sum()))
}

/// The mean factor of the change per iteration while it falls from 1e-2 to 1e-8 of the first one (amendment 1); `None` if it does not.
fn rate(s: &CoupledSolver) -> Option<f64> {
    let du: Vec<f64> = s.history.iter().map(|i| i.max_du).collect();
    let below = |share: f64| du.iter().position(|d| *d <= share * du[0]);
    let (from, to) = (below(1e-2)?, below(1e-8)?);
    (to > from).then(|| (du[to] / du[from]).powf(1.0 / (to - from) as f64))
}

/// The largest change in the last ten iterations.
fn moves(history: &[IterationInfo]) -> f64 {
    top(history.iter().rev().take(10).map(|i| i.max_du))
}

/// The largest amplification of ADR 1687, with the row sum in the Schur matrix.
fn amplification(cells: usize, aspect: f64, alpha: f64) -> f64 {
    let kappa = alpha * aspect * aspect / (aspect * aspect + 2.0);
    let mode = |k: usize| {
        let t = std::f64::consts::PI * k as f64 / cells as f64;
        let s2 = (0.5 * t).sin().powi(2);
        let row = 1.0 - kappa * t.cos();
        let rho = (1.0 - alpha) / row;
        let theta = 1.0 / (s2 + (1.0 - s2) / (1.0 - kappa));
        let g = (1.0 - s2) / row;
        let (sigma, g) = (theta * (s2 + g), theta * g);
        let (trace, det) = (1.0 - sigma - rho * g + rho, rho * (1.0 - sigma));
        let root = trace * trace - 4.0 * det;
        if root < 0.0 {
            det.sqrt()
        } else {
            0.5 * (trace.abs() + root.sqrt())
        }
    };
    top((1..cells).map(mode))
}

/// R0, R1, R2, and R8 for the flat cells.
#[test]
fn r0_to_r2_tall_cells_settle_with_the_row_sum() {
    let (mut wrong, mut n) = (Vec::new(), 0);
    for (alpha, aspect, blows_up) in [
        (0.9, 0.5, false),
        (0.9, 1.6, true),
        (0.9, 2.3, true),
        (0.9, 4.0, true),
        (0.9, 7.0, true),
        (0.9, 20.0, true),
        (0.5, 2.3, true),
        (0.5, 4.0, true),
    ] {
        for cells in [18, 45] {
            let f = row(cells, aspect, 1e5);
            let reference = after(coupled(&f, alpha, TODAY, Some(1e-10)), 400);
            let (today, key) = (coupled(&f, alpha, TODAY, None), coupled(&f, alpha, KEY, None));
            let (today, key) = (after(today, 400), after(key, 400));
            let moves = moves(&reference.history);
            let (far, near) = (apart(&today, &reference), apart(&key, &reference));
            let line = format!(
                "R {cells} cells, aspect {aspect}, alpha {alpha}: reference moves {moves:.1e}; today {far:.1e} away; with the key \
                 {near:.1e} away, |x| {:.2}; iterations and GMRES steps to 1e-8: today {:?}, with the key {:?}; \
                 rate with the key {:.3?}",
                amplification(cells, aspect, alpha),
                cost(&today),
                cost(&key),
                rate(&key)
            );
            println!("{line}");
            n += 1;
            let as_predicted = if blows_up { far > 1e-3 } else { far <= 1e-8 };
            for (id, met) in [("R0", moves <= 1e-9), ("R1", as_predicted), ("R2", near <= 1e-8)] {
                if !met {
                    wrong.push(format!("{id} {line}"));
                }
            }
        }
    }
    assert!(n == 16 && wrong.is_empty(), "{wrong:#?}");
}

/// R9 (amendment 1): the 14 boxes of ADR 1687 that blow up, `(alpha, aspect, cells, nu)`.
#[test]
fn r9_the_growing_boxes_of_f1602_settle_with_the_row_sum() {
    let mut boxes = Vec::new();
    for (alpha, aspect) in [(0.9, 1.45), (0.9, 1.7), (0.5, 1.95), (0.5, 2.6)] {
        boxes.extend([20, 50].map(|cells| (alpha, aspect, cells, 1e5)));
    }
    for (cells, aspect, limit) in [
        (10, 3.5, 335.0),
        (14, 6.0, 184.0),
        (20, 2.75, 72.7),
        (28, 4.5, 78.2),
        (20, 2.2, 40.8),
        (12, 1.7, 47.4),
    ] {
        boxes.push((0.9, aspect, cells, 3.0 * limit));
    }
    assert_eq!(boxes.len(), 14);
    let mut wrong = Vec::new();
    for (alpha, aspect, cells, nu) in boxes {
        let f = row(cells, aspect, nu);
        let end = |schur, linear| after(coupled(&f, alpha, schur, linear), 400);
        let (reference, today, key) = (end(TODAY, Some(1e-10)), end(TODAY, None), end(KEY, None));
        let moves = moves(&reference.history);
        let (far, near) = (apart(&today, &reference), apart(&key, &reference));
        let line = format!(
            "R9 {cells} cells, aspect {aspect}, alpha {alpha}, nu {nu}: reference moves {moves:.3e}; today {far:.1e} away; with the key \
             {near:.1e} away, |x| {:.2}, rate {:.3?}; iterations and GMRES steps to 1e-8: {:?}",
            amplification(cells, aspect, alpha),
            rate(&key),
            cost(&key)
        );
        println!("{line}");
        if !(moves <= 1e-9 && far > 1e-3 && near <= 1e-8) {
            wrong.push(line);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Compares the settled flow with that of the segregated solver, and prints R8.
fn same_flow(name: &str, f: &Flow, parts: usize) {
    let (r, stands) = segregated(f, 0.9);
    let (s, still) = settled(f, KEY);
    let (today, today_still) = settled(f, TODAY);
    let m = measure(&s, &r, parts);
    println!(
        "R3 {name}: m {m:.2e}; settled: segregated {stands} ({} iterations, moves {:.1e}), with the key {still}, today {today_still}; iterations and \
         GMRES steps to 1e-8: with the key {:?}, today {:?} (m {:.2e})",
        r.history.len(),
        moves(&r.history),
        cost(&s),
        cost(&today),
        measure(&today, &r, parts)
    );
    assert!(m <= 1e-8, "{name}: m {m:e}, settled {stands} {still}");
}

#[test]
fn r3a_one_row_has_the_flow_of_the_segregated_solver() {
    // on one row the velocity across it is rounding
    for aspect in [1.6, 2.3, 4.0, 7.0] {
        same_flow(&format!("one row, aspect {aspect}"), &row(18, aspect, 1000.0), 1);
    }
}

/// R3b, and its negative control R3d: another `alpha_u` of the segregated solver is another discrete problem.
#[test]
fn r3b_a_cavity_with_inertia_has_the_flow_of_the_segregated_solver() {
    let f = cavity();
    let other = measure(&settled(&f, KEY).0, &segregated(&f, 0.7).0, 2);
    println!("R3d: m {other:.2e} from alpha_u 0.7");
    assert!(other.is_finite() && other >= 1e-5, "R3d: {other:e}");
    same_flow("cavity, Re 400", &f, 2);
}

#[test]
fn r3c_a_turbulent_channel_has_the_flow_of_the_segregated_solver() {
    same_flow("channel, Re 20000", &channel(), 2);
}

/// The boxes of ADR 1620: `(flow, U)`.
fn boxes() -> Vec<(String, Flow, f64)> {
    let mut all = Vec::new();
    for (name, lower) in [("lid", 0.0), ("drag", 0.5)] {
        for cells in [10, 32] {
            for aspect in [0.8, 2.5] {
                let mut add = |rows: usize, stretch: f64, nu: f64, speed: f64| {
                    let along = if stretch == 1.0 {
                        Grading::Uniform
                    } else {
                        Grading::Expansion(stretch)
                    };
                    let size = [1.0, aspect * rows as f64 / cells as f64];
                    let sides = [lower * speed, speed];
                    let f = closed([cells, rows], size, along, nu, sides, ConvScheme::Central);
                    let what =
                        format!("{name} {cells} x {rows}, aspect {aspect}, stretch {stretch}, nu {nu}, U {speed}");
                    all.push((what, f, speed));
                };
                for rows in [1, 4] {
                    for (nu, speed) in [(500.0, 1.0), (5.0, 0.01), (5e4, 100.0), (0.05, 1.0), (5e-4, 0.01)] {
                        add(rows, 1.0, nu, speed);
                    }
                }
                add(1, 8.0, 500.0, 1.0);
            }
        }
    }
    all
}

#[test]
fn r5_the_boxes_of_adr_1620_settle_with_the_row_sum() {
    let all = boxes();
    assert_eq!(all.len(), 88);
    let (mut wrong, mut judged, mut worst) = (Vec::new(), 0, 0.0f64);
    for (name, f, speed) in all {
        let reference = after(coupled(&f, 0.9, TODAY, Some(1e-10)), 400);
        let moves = top(reference.history[390..].iter().map(|i| i.max_du)) / speed;
        let far = apart(&after(coupled(&f, 0.9, KEY, None), 400), &reference) / speed;
        let line = format!("R5 {name}: reference moves {moves:.1e}, {far:.1e} away");
        println!("{line}");
        if moves <= 1e-9 {
            judged += 1;
            worst = worst.max(far);
            if far > 1e-8 {
                wrong.push(line);
            }
        }
    }
    println!("R5: {judged} of 88 judged, the farthest {worst:.1e} away");
    assert!(judged >= 80 && wrong.is_empty(), "{judged} judged; {wrong:#?}");
}
