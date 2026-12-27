// ADR 1613: the record of this file, the primary ADR of its tests.
//! F-1485 (ADR 1613, ADR 1617): the coupled solver holds the mass balance on meshes one cell deep. Each of the 149 boxes of ADR 1613 and
//! of the 84 shapes of ADR 1617, both registered before they ran, ends within 1e-8 of the flow of a tight linear solve or is told that
//! it does not. The digests are compared with those of the code before in the gate. S1, S2, C3a: the boxes of ADR 1608 settle.

use rcfd_core::hash::fnv64;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, box_mesh, warp, Grading};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Walls {
    Spin,
    Lid,
    Shear,
    Rest,
}

/// What a case of ADR 1617 has besides the numbers of a [`Case`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Flat,
    Turned,
    Skewed,
    /// Inflow on the left, fixed pressure on the right.
    Through,
    /// Three-dimensional, 8 by 8 by 1 cells; `height` is the depth.
    Plate,
    /// Three-dimensional, `cells` by 1 by 1; `height` is both the height and the depth.
    Rod,
    /// Flat, under a body force.
    Forced,
}

#[derive(Clone, Copy)]
struct Case {
    cells: usize,
    rows: usize,
    height: f64,
    nu: f64,
    walls: Walls,
    stretch: f64,
    eddy: f64,
    shape: Shape,
}

/// The line of ADR 1613 for its cases, so that its records compare.
impl std::fmt::Debug for Case {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Case {
            cells,
            rows,
            height,
            nu,
            walls,
            stretch,
            eddy,
            shape,
        } = self;
        write!(
            f,
            "Case {{ cells: {cells:?}, rows: {rows:?}, height: {height:?}, nu: {nu:?}, walls: {walls:?}, stretch: {stretch:?}, eddy: {eddy:?} }}"
        )?;
        if *shape == Shape::Flat {
            Ok(())
        } else {
            write!(f, " {shape:?}")
        }
    }
}

const F: Case = Case {
    cells: 8,
    rows: 1,
    height: 0.2,
    nu: 1000.0,
    walls: Walls::Spin,
    stretch: 1.0,
    eddy: 0.0,
    shape: Shape::Flat,
};

/// The solver after `n` iterations, and the largest speed of cells and walls after each.
fn run(c: Case, tol: Option<f64>, n: usize) -> (CoupledSolver, Vec<f64>) {
    let along = if c.stretch == 1.0 {
        Grading::Uniform
    } else {
        Grading::Expansion(c.stretch)
    };
    let half = 0.5 * c.height;
    let uniform = Grading::Uniform;
    let mesh = match c.shape {
        Shape::Plate => box_mesh([8, 8, 1], [1.0, 1.0, c.height], [uniform; 3]).unwrap(),
        Shape::Rod => box_mesh([c.cells, 1, 1], [1.0, c.height, c.height], [uniform; 3]).unwrap(),
        _ => {
            let flat = box_2d_graded(c.cells, c.rows, 1.0, 2.0, [along, uniform], false, false).unwrap();
            let (sin, cos) = std::f64::consts::FRAC_PI_6.sin_cos();
            warp(&flat, |p| {
                let (x, y) = (p[0], (p[1] - 1.0) * half);
                match c.shape {
                    Shape::Turned => [cos * x - sin * y, sin * x + cos * y, p[2]],
                    Shape::Skewed => [x + 0.3 * y, y, p[2]],
                    _ => [x, y, p[2]],
                }
            })
            .unwrap()
        }
    };
    let ahead = match c.shape {
        Shape::Turned => [0.75f64.sqrt(), 0.5, 0.0],
        _ => [1.0, 0.0, 0.0],
    };
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    let mut p = ScalarField::uniform("p", &g, 0.0);
    for side in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"] {
        let Some(patch) = g.mesh.patch(side) else { continue };
        if c.shape == Shape::Through && side == "xmax" {
            u.set_bc(&g, side, Box::new(ZeroGradient)).unwrap();
            p.set_bc(&g, side, Box::new(FixedValue::scalar(0.0))).unwrap();
            continue;
        }
        let wall = |f: usize| -> Vec3 {
            let x = g.mesh.face_centres()[f];
            match c.walls {
                _ if c.shape == Shape::Through && side == "xmin" => ahead,
                Walls::Spin => [-x[1], x[0], 0.0],
                Walls::Lid | Walls::Shear if side == "ymax" => ahead,
                Walls::Shear if side == "ymin" => [-1.0, 0.0, 0.0],
                _ => vec3::ZERO,
            }
        };
        let values = patch.faces().map(wall).collect();
        u.set_bc(&g, side, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    let mut s = CoupledSettings::new(c.nu);
    s.convection = ConvScheme::Central;
    s.linear.tol_rel = tol.unwrap_or(s.linear.tol_rel);
    let mut s = CoupledSolver::new(g.clone(), u, p, s).unwrap();
    if c.shape == Shape::Forced || (c.walls == Walls::Rest && c.shape == Shape::Flat) {
        s.body_force = Some(BodyForce::uniform(&g, [1.0, -9.81, 0.0]));
    }
    if c.eddy > 0.0 {
        let eddy = |x: &Vec3| (0.41 * (half - x[1].abs())).powi(2) / c.height;
        s.nu_face = Some(g.mesh.face_centres().iter().map(|x| c.nu + c.eddy * eddy(x)).collect());
    }
    let walls = s.u.boundary_values(&g);
    let still = walls.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
    let mut top = Vec::new();
    for _ in 0..n {
        s.iterate();
        top.push(
            s.u.values
                .iter()
                .map(|v| vec3::norm(*v))
                .fold(still, |m, v| if v.is_nan() || v > m { v } else { m }),
        );
    }
    (s, top)
}

/// ADR 1617: the reference is finite, stands still, and was neither held nor told.
fn stands(r: &CoupledSolver, top: f64) -> bool {
    let still = r.history.iter().rev().take(10).all(|i| i.max_du <= 1e-10 * top);
    finite(r) && still && r.continuity_held_from.is_none() && r.mass_unsolved_at.is_none()
}

fn finite(s: &CoupledSolver) -> bool {
    let mut all = s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi);
    all.all(|x| x.is_finite())
}

fn new_cases() -> Vec<(&'static str, Case)> {
    let mut all = Vec::new();
    for nu in [30.0, 300.0, 1e4] {
        for walls in [Walls::Spin, Walls::Lid] {
            for height in [0.02, 1.0] {
                for rows in [1, 3] {
                    all.push((
                        "G1",
                        Case {
                            rows,
                            height,
                            nu,
                            walls,
                            ..F
                        },
                    ));
                }
            }
            all.push((
                "G2",
                Case {
                    nu,
                    walls,
                    stretch: 10.0,
                    ..F
                },
            ));
        }
    }
    let walls = Walls::Rest;
    for nu in [30.0, 1e4] {
        for height in [0.02, 1.0] {
            all.push(("G3", Case { nu, height, walls, ..F }));
        }
    }
    for (rows, nu) in [(1, 0.01), (8, 1000.0), (8, 0.01)] {
        all.push(("G4", Case { rows, nu, walls, ..F }));
    }
    for rows in [1, 3] {
        for eddy in [1.0, 1e4] {
            all.push((
                "G5",
                Case {
                    rows,
                    nu: 0.01,
                    eddy,
                    walls: Walls::Lid,
                    ..F
                },
            ));
        }
    }
    all
}

fn g6() -> Vec<Case> {
    let mut all = Vec::new();
    for rows in [1, 2] {
        for cells in [12, 24] {
            for aspect in [0.5, 1.0, 2.0] {
                for nu in [200.0, 2000.0, 2e4] {
                    for walls in [Walls::Spin, Walls::Lid, Walls::Shear] {
                        let height = aspect * rows as f64 / cells as f64;
                        all.push(Case {
                            cells,
                            rows,
                            height,
                            nu,
                            walls,
                            ..F
                        });
                    }
                }
            }
        }
    }
    all
}

fn digest(s: &CoupledSolver) -> u64 {
    let all = s.u.values.iter().flatten().chain(&s.p.values).chain(&s.phi);
    fnv64(&all.flat_map(|x| x.to_bits().to_le_bytes()).collect::<Vec<u8>>())
}

/// The largest difference of the velocity from the reference, over the largest speed of that.
fn apart(s: &CoupledSolver, r: &CoupledSolver, reference: f64) -> f64 {
    let gaps = (s.u.values.iter().zip(&r.u.values)).map(|(a, b)| vec3::norm(vec3::sub(*a, *b)));
    gaps.fold(0.0, |m: f64, d| if d.is_nan() || d > m { d } else { m }) / reference
}

/// The family of ADR 1617.
fn shapes() -> Vec<(&'static str, Case)> {
    let mut all = Vec::new();
    for nu in [500.0, 5000.0] {
        let row = |cells: usize, rows: usize, aspect: f64, walls| Case {
            cells,
            rows,
            height: aspect * rows as f64 / cells as f64,
            nu,
            walls,
            ..F
        };
        for walls in [Walls::Spin, Walls::Lid] {
            let one = row(16, 1, 3.0, walls);
            for aspect in [1.5, 3.0, 5.0] {
                all.extend([16, 40].map(|cells| ("N1", row(cells, 1, aspect, walls))));
            }
            for aspect in [2.0, 4.0] {
                all.extend([2, 3].map(|rows| ("N2", row(16, rows, aspect, walls))));
            }
            all.extend([5.0, 0.2].map(|stretch| ("N3", Case { stretch, ..one })));
            all.extend([Shape::Turned, Shape::Skewed].map(|shape| ("N4", Case { shape, ..one })));
            for aspect in [1.5, 3.0] {
                let deep = |cells, shape| Case {
                    shape,
                    ..row(cells, 1, aspect, walls)
                };
                all.push(("N6", deep(8, Shape::Plate)));
                all.push(("N6", deep(16, Shape::Rod)));
            }
            let shape = Shape::Forced;
            all.push(("N7", Case { shape, ..one }));
        }
        for walls in [Walls::Rest, Walls::Lid] {
            let shape = Shape::Through;
            all.extend([1.5, 3.0].map(|aspect| {
                let c = row(16, 1, aspect, walls);
                ("N5", Case { shape, ..c })
            }));
        }
    }
    all
}

/// O2 to O4 of ADR 1617; the lines `O1` are compared with those of the code before.
fn judge(all: Vec<(&'static str, Case)>) {
    let (n, mut wrong, mut held) = (all.len(), Vec::new(), 0);
    for (group, c) in all {
        let ((s, _), (r, rtop)) = (run(c, None, 400), run(c, Some(1e-10), 400));
        let reference = *rtop.last().unwrap();
        // fluid at rest has no speed to compare with: below 1e-9 m/s it is at rest, as in ADR 1613
        let rest = c.walls == Walls::Rest && c.shape == Shape::Flat;
        let scale = if rest { 0.1 } else { reference };
        let (far, stands) = (apart(&s, &r, scale), stands(&r, scale));
        let (now, told) = (stands && finite(&s) && far <= 1e-8, s.mass_unsolved_at.is_some());
        println!(
            "O1 {group} {c:?}: settles {now} stands {stands} told {told} away {far:.1e} digest {:016x} reference {:016x}",
            digest(&s),
            digest(&r)
        );
        if let Some(from) = s.continuity_held_from {
            held += 1;
            println!(
                "held from {from}: {group} {c:?}: settles {now}, told {told}, {far:.1e} away, {} GMRES iterations against {}",
                s.linear_iterations, r.linear_iterations
            );
        }
        if now == told {
            wrong.push(format!(
                "{group} {c:?}: settles {now}, told {told}, reference stands {stands}, {far:e} away"
            ));
        }
    }
    println!("O: {held} of {n} held, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn o_every_new_shape_settles_or_is_told() {
    let all = shapes();
    assert_eq!(all.len(), 84);
    judge(all);
}

/// Q: the cases of ADR 1613, a regression.
#[test]
fn o_every_new_case_settles_or_is_told() {
    let mut all = new_cases();
    all.extend(g6().into_iter().map(|c| ("G6", c)));
    assert_eq!(all.len(), 149);
    judge(all);
}

/// S1, S2 (all but the wedge, which `coupled_one_cell_f1482` has) and C3a: these boxes settle, and nothing is told.
#[test]
fn s1_the_boxes_of_adr_1608_settle() {
    let lid = |nu: f64| Case {
        nu,
        walls: Walls::Lid,
        ..F
    };
    for (id, c, n) in [
        ("S1", F, 200),
        ("S2 one side moves", lid(1000.0), 200),
        ("S2 40 cells long", Case { cells: 40, ..F }, 200),
        ("C3a", lid(100.0), 400),
    ] {
        let ((s, _), (r, rtop)) = (run(c, None, n), run(c, Some(1e-10), n));
        let far = apart(&s, &r, *rtop.last().unwrap());
        println!(
            "{id}: {far:.3e} (limit 1e-8), held from {:?}, {} GMRES iterations against {}",
            s.continuity_held_from, s.linear_iterations, r.linear_iterations
        );
        assert!(far <= 1e-8, "{id}: {far:e}");
        assert_eq!(s.mass_unsolved_at, None, "{id}");
    }
}
