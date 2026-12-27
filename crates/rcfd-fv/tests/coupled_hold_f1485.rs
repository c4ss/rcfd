// ADR 1613: the record of this file, the primary ADR of its tests.
//! F-1485 (ADR 1613): the coupled solver holds the mass balance on meshes one cell deep. O1 to O4: 149 boxes, registered before they
//! ran; each settles to the flow of a tight linear solve or is told that it does not. The digests are compared with those of the code
//! before in the gate. S1, S2, C3a: the boxes of ADR 1608 settle.

use rcfd_core::hash::fnv64;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::coupled::{CoupledSettings, CoupledSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d_graded, warp, Grading};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Walls {
    Spin,
    Lid,
    Shear,
    Rest,
}

#[derive(Clone, Copy, Debug)]
struct Case {
    cells: usize,
    rows: usize,
    height: f64,
    nu: f64,
    walls: Walls,
    stretch: f64,
    eddy: f64,
}

const F: Case = Case {
    cells: 8,
    rows: 1,
    height: 0.2,
    nu: 1000.0,
    walls: Walls::Spin,
    stretch: 1.0,
    eddy: 0.0,
};

/// The solver after `n` iterations, and the largest speed of cells and walls after each.
fn run(c: Case, tol: Option<f64>, n: usize) -> (CoupledSolver, Vec<f64>) {
    let along = if c.stretch == 1.0 {
        Grading::Uniform
    } else {
        Grading::Expansion(c.stretch)
    };
    let flat = box_2d_graded(c.cells, c.rows, 1.0, 2.0, [along, Grading::Uniform], false, false).unwrap();
    let half = 0.5 * c.height;
    let mesh = warp(&flat, |p| [p[0], (p[1] - 1.0) * half, p[2]]).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut u = VectorField::uniform("u", &g, vec3::ZERO);
    for side in ["xmin", "xmax", "ymin", "ymax"] {
        let wall = |f: usize| -> Vec3 {
            let x = g.mesh.face_centres()[f];
            match c.walls {
                Walls::Spin => [-x[1], x[0], 0.0],
                Walls::Lid | Walls::Shear if side == "ymax" => [1.0, 0.0, 0.0],
                Walls::Shear if side == "ymin" => [-1.0, 0.0, 0.0],
                _ => vec3::ZERO,
            }
        };
        let values = g.mesh.patch(side).unwrap().faces().map(wall).collect();
        u.set_bc(&g, side, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    let mut s = CoupledSettings::new(c.nu);
    s.convection = ConvScheme::Central;
    s.linear.tol_rel = tol.unwrap_or(s.linear.tol_rel);
    let mut s = CoupledSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), s).unwrap();
    if c.walls == Walls::Rest {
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

fn settles(c: Case, s: &CoupledSolver, top: &[f64], reference: f64) -> bool {
    if c.walls == Walls::Rest {
        return *top.last().unwrap() < 1e-9;
    }
    s.history.iter().rev().take(10).all(|i| i.max_du <= 1e-10 * reference)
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

/// O2 to O4 for all 149 cases; the lines `O1` are compared with those of the code before.
#[test]
fn o_every_new_case_settles_or_is_told() {
    let mut all = new_cases();
    all.extend(g6().into_iter().map(|c| ("G6", c)));
    assert_eq!(all.len(), 149);
    let (mut wrong, mut held) = (Vec::new(), 0);
    for (group, c) in all {
        let ((s, top), (r, rtop)) = (run(c, None, 400), run(c, Some(1e-10), 400));
        let reference = *rtop.last().unwrap();
        let (now, tight) = (settles(c, &s, &top, reference), settles(c, &r, &rtop, reference));
        let far = if c.walls == Walls::Rest {
            0.0
        } else {
            apart(&s, &r, reference)
        };
        let told = s.mass_unsolved_at.is_some();
        println!(
            "O1 {group} {c:?}: settles {now} digest {:016x} reference {:016x}",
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
        if now == told || (now && tight && (far.is_nan() || far > 1e-8)) {
            wrong.push(format!(
                "{group} {c:?}: settles {now}, told {told}, reference settles {tight}, {far:e} away"
            ));
        }
    }
    println!("O: {held} of 149 held, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{wrong:#?}");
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
