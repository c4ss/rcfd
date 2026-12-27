//! F-1491 (ADR 1620): the linear solve of the coupled solver stops by one norm over momentum and continuity rows, whose units differ,
//! so the same flow in other units ends otherwise (U1). With `same_units` every box ends on its solution (S1, S2).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, Grading};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
struct Case {
    cells: usize,
    rows: usize,
    aspect: f64,
    /// The speed of the lower side over that of the upper one.
    lower: f64,
    nu: f64,
    speed: f64,
    stretch: f64,
}

fn family() -> Vec<Case> {
    let mut all = Vec::new();
    for lower in [0.0, 0.5] {
        for cells in [10, 32] {
            for aspect in [0.8, 2.5] {
                let c = Case {
                    cells,
                    rows: 1,
                    aspect,
                    lower,
                    nu: 500.0,
                    speed: 1.0,
                    stretch: 1.0,
                };
                for rows in [1, 4] {
                    for (nu, speed) in [(500.0, 1.0), (5.0, 0.01), (5e4, 100.0), (0.05, 1.0), (5e-4, 0.01)] {
                        all.push(Case { rows, nu, speed, ..c });
                    }
                }
                all.push(Case { stretch: 8.0, ..c });
            }
        }
    }
    all
}

/// The solver after 400 iterations from rest.
fn run(c: Case, linear: f64, same_units: bool) -> CoupledSolver {
    let along = match c.stretch {
        1.0 => Grading::Uniform,
        r => Grading::Expansion(r),
    };
    let height = c.aspect * c.rows as f64 / c.cells as f64;
    let mesh = box_2d_graded(c.cells, c.rows, 1.0, height, [along, Grading::Uniform], false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    for (side, x) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", c.lower), ("ymax", 1.0)] {
        let n = g.mesh.patch(side).unwrap().faces().count();
        let wall = Profile::PerFace(vec![[x * c.speed, 0.0, 0.0]; n]);
        u.set_bc(&g, side, Box::new(FixedValue(wall))).unwrap();
    }
    let mut s = CoupledSettings::new(c.nu);
    s.convection = ConvScheme::Central;
    s.linear.tol_rel = linear;
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = CoupledSolver::new(g, u, p, s).unwrap();
    s.same_units = same_units;
    for _ in 0..400 {
        s.iterate();
    }
    s
}

/// The largest difference of the velocity, over the speed of the upper side; infinite if one is no number.
fn apart(s: &CoupledSolver, r: &CoupledSolver, speed: f64) -> f64 {
    let gap = |(a, b): (&Vec3, &Vec3)| vec3::norm(vec3::sub(*a, *b)) / speed;
    let gaps = s.u.values.iter().zip(&r.u.values).map(gap);
    gaps.fold(0.0, |m, d| if d.is_nan() { f64::INFINITY } else { d.max(m) })
}

#[test]
fn u1_s1_s2_rows_of_one_unit_settle_every_box() {
    let all = family();
    assert_eq!(all.len(), 88);
    let (mut wrong, mut judged, mut blown, mut settled) = (Vec::new(), 0, Vec::new(), Vec::new());
    for c in all {
        let [reference, plain, keyed] = [(1e-10, false), (1e-3, false), (1e-3, true)].map(|(t, k)| run(c, t, k));
        let last = reference.history.iter().rev().take(10);
        let stands = last.into_iter().all(|i| i.max_du <= 1e-10 * c.speed) && reference.mass_unsolved_at.is_none();
        let [before, after] = [&plain, &keyed].map(|s| apart(s, &reference, c.speed));
        println!(
            "K {c:?}: stands {stands} without {before:.1e} told {:?} with {after:.1e} told {:?} gmres {} {}",
            plain.mass_unsolved_at, keyed.mass_unsolved_at, plain.linear_iterations, keyed.linear_iterations
        );
        judged += usize::from(stands);
        if stands && after > 1e-8 {
            wrong.push(format!("{c:?}: {after:e} away"));
        }
        if c.rows == 1 && c.stretch == 1.0 {
            match c.nu {
                500.0 => blown.push(stands && before > 1e-3),
                5.0 => settled.push(stands && before <= 1e-8),
                _ => {}
            }
        }
    }
    let shown = blown.iter().zip(&settled).filter(|(a, b)| **a && **b).count();
    println!(
        "U1: {shown} of {}; S2: {judged} of 88 judged; S1: {} wrong",
        blown.len(),
        wrong.len()
    );
    assert!(wrong.is_empty(), "S1 {wrong:#?}");
    assert!(judged >= 80, "S2 {judged}");
    assert!(blown.len() == 8 && settled.len() == 8 && shown >= 6, "U1 {shown}");
}
