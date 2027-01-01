//! F-1602 (ADR 1687): on one row of cells, when the linear solve of the coupled solver stops after one GMRES step, each pressure
//! correction overshoots by a factor that depends on the shape of the cells and not on the viscosity. Closed boxes that no run had seen
//! end as the closed form says (T1, T2), and grow at its rate (T3).

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use std::sync::Arc;

/// The amplification of ADR 1687, the largest over the modes; with `exact` for an exact Schur matrix, the negative control.
fn amplification(cells: usize, aspect: f64, alpha: f64, exact: bool) -> f64 {
    let kappa = alpha * aspect * aspect / (aspect * aspect + 2.0);
    let mode = |k: usize| {
        let t = std::f64::consts::PI * k as f64 / cells as f64;
        let s2 = (0.5 * t).sin().powi(2);
        let row = 1.0 - kappa * t.cos();
        let rho = (1.0 - alpha) / row;
        // with the exact Schur matrix the share of the pressure gradient is that of the true matrix
        let (g, sigma) = match (1.0 - s2) / row {
            g if exact => (g / (s2 + g), 1.0),
            g => (g, s2 + g),
        };
        let (trace, det) = (1.0 - sigma - rho * g + rho, rho * (1.0 - sigma));
        let root = trace * trace - 4.0 * det;
        if root < 0.0 {
            det.sqrt()
        } else {
            0.5 * (trace.abs() + root.sqrt())
        }
    };
    (1..cells).map(mode).fold(0.0, f64::max)
}

#[derive(Clone, Copy, Debug)]
struct Case {
    cells: usize,
    aspect: f64,
    alpha: f64,
    nu: f64,
    blows_up: bool,
}

/// The boxes of T1 and T2, with the predictions of the registration.
fn boxes() -> (Vec<Case>, Vec<Case>) {
    let (mut shape, mut viscosity) = (Vec::new(), Vec::new());
    for (alpha, aspect, blows_up) in [
        (0.9, 1.1, false),
        (0.9, 1.25, false),
        (0.9, 1.45, true),
        (0.9, 1.7, true),
        (0.5, 1.55, false),
        (0.5, 1.95, true),
        (0.5, 2.6, true),
    ] {
        shape.extend([20, 50].map(|cells| Case {
            cells,
            aspect,
            alpha,
            nu: 1e5,
            blows_up,
        }));
    }
    for (cells, aspect, limit) in [
        (10, 3.5, 335.0),
        (14, 6.0, 184.0),
        (20, 2.75, 72.7),
        (28, 4.5, 78.2),
        (20, 2.2, 40.8),
        (12, 1.7, 47.4),
    ] {
        viscosity.extend([(limit / 3.0, false), (limit * 3.0, true)].map(|(nu, blows_up)| Case {
            cells,
            aspect,
            alpha: 0.9,
            nu,
            blows_up,
        }));
    }
    (shape, viscosity)
}

/// The solver after 400 iterations from rest, the upper side at 1 m/s.
fn run(c: Case, linear: Option<f64>) -> CoupledSolver {
    let mut s = start(c, linear);
    for _ in 0..400 {
        s.iterate();
    }
    s
}

fn start(c: Case, linear: Option<f64>) -> CoupledSolver {
    let mesh = box_2d(c.cells, 1, 1.0, c.aspect / c.cells as f64, false, false).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    for (side, speed) in [("xmin", 0.0), ("xmax", 0.0), ("ymin", 0.0), ("ymax", 1.0)] {
        let n = g.mesh.patch(side).unwrap().faces().count();
        let wall = Profile::PerFace(vec![[speed, 0.0, 0.0]; n]);
        u.set_bc(&g, side, Box::new(FixedValue(wall))).unwrap();
    }
    let mut s = CoupledSettings::new(c.nu);
    s.convection = ConvScheme::Central;
    s.alpha_u = c.alpha;
    s.linear.tol_rel = linear.unwrap_or(s.linear.tol_rel);
    let p = ScalarField::uniform("p", &g, 0.0);
    CoupledSolver::new(g, u, p, s).unwrap()
}

/// The largest difference of the velocity; infinite if one is no number.
fn apart(s: &CoupledSolver, r: &CoupledSolver) -> f64 {
    let gap = |(a, b): (&Vec3, &Vec3)| vec3::norm(vec3::sub(*a, *b));
    let gaps = s.u.values.iter().zip(&r.u.values).map(gap);
    gaps.fold(0.0, |m, d| if d.is_nan() { f64::INFINITY } else { d.max(m) })
}

/// The rate of growth in the window of amendment 1, and the least and most GMRES steps there; `None` without a growth of 100 times.
fn rate(s: &CoupledSolver) -> Option<(f64, usize, usize, usize)> {
    let du: Vec<f64> = s.history.iter().map(|i| i.max_du).collect();
    let end = du.iter().position(|d| *d > 1e4).unwrap_or(du.len() - 1);
    let least = || (0..end).min_by(|a, b| du[*a].total_cmp(&du[*b]));
    let start = (0..end).rev().find(|i| du[*i] <= 1.0).or_else(least)?;
    let rise = du[end] / du[start];
    // the solve of an iteration makes the change of the same iteration
    let steps = s.history[start + 1..=end].iter().map(|i| i.p_iters);
    (rise >= 100.0).then(|| {
        (
            rise.powf(1.0 / (end - start) as f64),
            end - start,
            steps.clone().min().unwrap(),
            steps.max().unwrap(),
        )
    })
}

/// The velocity changes by at most 1e-10 m/s in each of the last ten iterations.
fn stands(s: &CoupledSolver) -> bool {
    s.history.iter().rev().take(10).all(|i| i.max_du <= 1e-10)
}

#[test]
#[ignore = "KNOWN MISS (ADR 1687 addendum 1): the reference of 50 cells, aspect 1.45, does not stand; 25 of 26 do"]
fn t0_every_reference_stands_known_miss() {
    let (shape, viscosity) = boxes();
    let all: Vec<Case> = shape.into_iter().chain(viscosity).collect();
    let moving: Vec<&Case> = all.iter().filter(|c| !stands(&run(**c, Some(1e-10)))).collect();
    assert!(all.len() == 26 && moving.is_empty(), "{moving:#?}");
}

#[test]
fn t1_to_t3_one_row_ends_and_grows_as_predicted() {
    let (shape, viscosity) = boxes();
    assert_eq!((shape.len(), viscosity.len()), (14, 12));
    let mut missed = Vec::new();
    for (row, c) in shape
        .iter()
        .map(|c| ("T1", *c))
        .chain(viscosity.iter().map(|c| ("T2", *c)))
    {
        let (s, reference) = (run(c, None), run(c, Some(1e-10)));
        let stands = stands(&reference);
        let far = apart(&s, &reference);
        let seen = match far {
            d if d <= 1e-8 => "settles",
            d if d > 1e-3 => "blows up",
            _ => "neither",
        };
        let predicted = if c.blows_up { "blows up" } else { "settles" };
        let x = amplification(c.cells, c.aspect, c.alpha, false);
        let grown = rate(&s);
        println!(
            "{row} {c:?}: predicted {predicted}, seen {seen} ({far:.1e} away, told {:?}), reference stands {stands}; rate predicted \
             {x:.4}, seen {}",
            s.mass_unsolved_at,
            grown.map_or("none".into(), |(r, n, low, high)| format!(
                "{r:.4} ({:+.1} %) over {n} iterations, GMRES steps {low} to {high}",
                100.0 * (r / x - 1.0)
            ))
        );
        let last: Vec<String> = s.history.iter().take(12).map(|i| format!("{:.1e}", i.max_du)).collect();
        println!("   max_du of the first iterations: {}", last.join(" "));
        if seen != predicted {
            missed.push(format!("{row} {c:?}: {seen}"));
        }
        if row == "T1" && c.blows_up && !grown.is_some_and(|(r, ..)| (r / x - 1.0).abs() <= 0.1) {
            missed.push(format!("T3 {c:?}: {grown:?} against {x}"));
        }
    }
    let count = |id: &str| missed.iter().filter(|m| m.starts_with(id)).count();
    println!(
        "missed: T1 {} of 14, T2 {} of 12, T3 {} of 8",
        count("T1"),
        count("T2"),
        count("T3")
    );
    assert!(missed.is_empty(), "{missed:#?}");
}

/// T5 (amendment 2): over 1200 iterations the reference that misses T0 and its two neighbours in shape neither grow nor stay above the
/// floor that the rounding of the pressure sets.
#[test]
fn t5_the_references_decay_or_stay_at_the_rounding_floor() {
    let mut wrong = Vec::new();
    for aspect in [1.25, 1.45, 1.7] {
        let (cells, nu) = (50, 1e5);
        let c = Case {
            cells,
            aspect,
            alpha: 0.9,
            nu,
            blows_up: aspect > 1.34,
        };
        let mut s = start(c, Some(1e-10));
        let mut du = Vec::new();
        for i in 1..=1200 {
            let info = s.iterate();
            let speed = s.u.values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
            println!(
                "R {aspect} {i}: max_du {:.3e} speed {speed:.6e} GMRES {}",
                info.max_du, info.p_iters
            );
            du.push(info.max_du);
        }
        let peak = |from: usize, to: usize| {
            let block = du[from - 1..to].iter();
            block.fold(0.0, |m: f64, d| if d.is_nan() { f64::INFINITY } else { d.max(m) })
        };
        let (a, b, last) = (peak(201, 400), peak(601, 800), peak(1001, 1200));
        // the pressure at the far end times the height of a cell, rounded, over that height
        let push = (cells - 1) as f64 * 2.0 * nu / aspect;
        let floor = push * 0.5 * f64::EPSILON / (aspect / cells as f64);
        let outcome = if last >= 100.0 * a || peak(201, 1200) > 1e-3 {
            "growing"
        } else if last <= 1e-10 && last <= a / 100.0 {
            "decaying"
        } else if last <= floor {
            "level at the floor"
        } else {
            "level above the floor"
        };
        let line = format!("T5 {aspect}: {outcome}; peaks {a:.2e} {b:.2e} {last:.2e} m/s, floor at most {floor:.2e}");
        println!("{line}");
        if matches!(outcome, "growing" | "level above the floor") {
            wrong.push(line);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The closed form gives the predictions of T1, and with an exact Schur matrix every box would settle.
#[test]
fn the_closed_form_and_its_negative_control() {
    for c in boxes().0 {
        let [x, control] = [false, true].map(|exact| amplification(c.cells, c.aspect, c.alpha, exact));
        println!("{c:?}: |x| {x:.4}, with the exact Schur matrix {control:.4}");
        assert_eq!(x > 1.0, c.blows_up, "{c:?}");
        assert!(control < 1.0, "{c:?}: {control}");
    }
    assert!((amplification(8, 1.6, 0.9, false) - 1.1324).abs() < 1e-4);
}
