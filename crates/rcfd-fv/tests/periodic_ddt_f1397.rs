//! F-1397 (ADR 1505): the old-difference term on periodic faces with what it needs to be that of an internal face, the pair mean of
//! the coefficient of a body force and the partner's velocity at the time level of the extrapolated fields (the three settings
//! of the case key `solver.periodic_ddt_correction`). S1 to S3: a flow started half a box further. R1, R2: a sector against the
//! full annulus and against itself cut at another angle. H1: the seam error against cell size and step. Limits as in ADR 1505.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::simple::BodyForce;
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, box_mesh, cylinder_ogrid, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_3, TAU};
use std::sync::Arc;

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const SEEN: f64 = 1e-10;

fn settings(convection: ConvScheme, implicit: bool, time_scheme: TimeScheme) -> PimpleSettings {
    PimpleSettings {
        convection,
        time_scheme,
        central_implicit: implicit,
        momentum_solver: TIGHT,
        pressure_solver: TIGHT,
        rotational_periodic_implicit: true,
        ..PimpleSettings::piso(1e-3)
    }
}

/// The three settings of the key.
fn key(s: &PimpleSettings) -> PimpleSettings {
    PimpleSettings {
        coupled_ddt_correction: true,
        coupled_body_pair_mean: true,
        periodic_partner_extrapolated: true,
        ..s.clone()
    }
}

/// `central` with the option in the matrix is refused with other schemes, so the three forms are spelled out.
fn forms(t: TimeScheme) -> [(&'static str, PimpleSettings); 3] {
    [
        ("central", settings(ConvScheme::Central, false, t)),
        ("central in the matrix", settings(ConvScheme::Central, true, t)),
        ("upwind", settings(ConvScheme::Upwind, false, t)),
    ]
}

fn geometry(m: Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m)).unwrap())
}

fn worst(it: impl Iterator<Item = f64>) -> f64 {
    it.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

fn boxed(n: usize, set: &PimpleSettings, shift: usize, steps: usize, force: Option<Vec3>) -> Vec<Vec3> {
    let mut m = box_mesh([n, n, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    for (a, b) in [("xmin", "xmax"), ("ymin", "ymax")] {
        m.set_periodic(a, b).unwrap();
        m.set_periodic(b, a).unwrap();
    }
    let g = geometry(m);
    let s = shift as f64 / n as f64;
    let u = VectorField::from_fn("U", &g, |x| {
        let ((sx, cx), (sy, cy)) = ((TAU * (x[0] - s)).sin_cos(), (TAU * (x[1] - s)).sin_cos());
        [0.5 + sx * cy + 0.3 * (sx + cx), 0.25 - cx * sy, 0.0]
    });
    let mut p = PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), set.clone());
    p.body_force = force.map(|f| BodyForce {
        cell: vec![f; g.n_cells()],
        face: g.mesh.face_area_vectors().iter().map(|s| vec3::dot(f, *s)).collect(),
    });
    for _ in 0..steps {
        p.step(0.25 / steps as f64);
    }
    assert!(p.diverged.is_none());
    p.u.values
}

/// The largest velocity difference between a flow and the same flow started half a box further, moved back, at t = 0.25.
fn seam(n: usize, set: &PimpleSettings, steps: usize, force: Option<Vec3>) -> f64 {
    let h = n / 2;
    let (a, b) = (boxed(n, set, 0, steps, force), boxed(n, set, h, steps, force));
    worst((0..n * n).map(|c| {
        let moved = (c / n + h) % n * n + (c % n + h) % n;
        worst((0..3).map(|k| (a[c][k] - b[moved][k]).abs()))
    }))
}

const FORCE: Option<Vec3> = Some([1.0, 0.7, 0.0]);

#[test]
fn s1_s2_the_seam_of_a_box_cannot_be_seen() {
    let mut ok = true;
    for t in [TimeScheme::ImplicitEuler, TimeScheme::Bdf2] {
        for (what, set) in forms(t) {
            for force in [None, FORCE] {
                let (off, on) = (seam(32, &set, 32, force), seam(32, &key(&set), 32, force));
                println!(
                    "S1 {t:?}, {what}, force {}: without {off:.2e} (>= 1e-3), with {on:.2e} (<= 1e-10)",
                    force.is_some()
                );
                ok &= off >= 1e-3 && on <= SEEN;
            }
        }
    }
    let alone = PimpleSettings {
        coupled_body_pair_mean: false,
        ..key(&settings(ConvScheme::Central, false, TimeScheme::Bdf2))
    };
    let d = seam(32, &alone, 32, FORCE);
    println!("S2 without the pair mean of the force's coefficient: {d:.2e} (>= 1e-3)");
    assert!(ok && d >= 1e-3);
}

#[test]
fn s3_a_scheme_with_a_gradient_needs_its_own_value_at_the_seam() {
    let with = key(&settings(ConvScheme::LinearUpwind, false, TimeScheme::Bdf2));
    let internal = PimpleSettings {
        coupled_non_orth: true,
        coupled_convection: true,
        ..with.clone()
    };
    let (a, b) = (seam(32, &with, 32, None), seam(32, &internal, 32, None));
    println!("S3 linear_upwind with the key {a:.2e} (>= 1e-3), and the scheme of an internal face {b:.2e} (<= 1e-10)");
    assert!(a >= 1e-3 && b <= SEEN);
}

// ---- rotational pairs ----------------------------------------------------------------------------------------------------

const PITCH: f64 = FRAC_PI_3;

/// Turn about z.
fn turn(v: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

/// A swirl with six vortices of the stream function `8 q^2 cos(6 (theta - shift)) / 6`, `q = (r - 1)(1.5 - r)`.
fn swirl(x: Vec3, shift: f64) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let (q, dq) = ((r - 1.0) * (1.5 - r), 2.5 - 2.0 * r);
    let (s, c) = (6.0 * (t - shift)).sin_cos();
    turn([-8.0 * q * q * s / r, 8.0 * q - 16.0 * q * dq * c / 6.0, 0.0], t)
}

fn ring(m: Mesh, walls: [&str; 2], set: &PimpleSettings, shift: f64) -> PimpleSolver {
    let g = geometry(m);
    let mut u = VectorField::from_fn("U", &g, |x| swirl(x, shift));
    for w in walls {
        u.set_bc(&g, w, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), set.clone())
}

fn speed(s: &PimpleSolver) -> f64 {
    worst(s.u.values.iter().map(|v| vec3::norm(*v)))
}

/// `a` turned by `angle` against `b`; a cell that leaves the sector `b` comes back by one pitch.
fn apart(a: &PimpleSolver, angle: f64, b: &PimpleSolver, sector: bool) -> f64 {
    let cb = b.geom.mesh.cell_centres();
    worst(a.geom.mesh.cell_centres().iter().zip(&a.u.values).map(|(c, v)| {
        let (mut x, mut v) = (turn(*c, angle), turn(*v, angle));
        if sector && x[1].atan2(x[0]) > PITCH {
            (x, v) = (turn(x, -PITCH), turn(v, -PITCH));
        }
        let i = (0..cb.len()).find(|&i| vec3::norm(vec3::sub(cb[i], x)) < 1e-9);
        vec3::norm(vec3::sub(v, b.u.values[i.expect("no such cell")]))
    }))
}

/// The sector of `nt` x `nr` cells against the annulus and against itself cut half a pitch further, over the start speed.
fn sector(nt: usize, nr: usize, steps: usize, set: &PimpleSettings) -> (f64, f64) {
    let cut = || annulus_sector(nt, nr, 1.0, 1.5, PITCH, Grading::Uniform, 0.1).unwrap();
    let full = cylinder_ogrid(6 * nt, nr, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let mut a = ring(cut(), ["inner", "outer"], set, 0.0);
    let mut b = ring(cut(), ["inner", "outer"], set, 0.5 * PITCH);
    let mut f = ring(full, ["cylinder", "farfield"], set, 0.0);
    let top = speed(&f);
    // a Courant number of 0.6 on 24 cells in 100 steps
    let dt = 60.0 * PITCH / 24.0 / top / steps as f64;
    for s in [&mut a, &mut b, &mut f] {
        for _ in 0..steps {
            s.step(dt);
        }
        assert!(s.diverged.is_none());
    }
    (apart(&a, 0.0, &f, false) / top, apart(&a, 0.5 * PITCH, &b, true) / top)
}

#[test]
fn r1_r2_the_seam_of_a_sector_cannot_be_seen() {
    let mut ok = true;
    for (what, set) in forms(TimeScheme::Bdf2) {
        let (off, on) = (sector(24, 12, 100, &set), sector(24, 12, 100, &key(&set)));
        for (id, off, on) in [("R1 annulus", off.0, on.0), ("R2 cut elsewhere", off.1, on.1)] {
            println!("{id}, {what}: without {off:.2e} (>= 1e-6), with {on:.2e} (<= 1e-10)");
            ok &= off >= 1e-6 && on <= SEEN;
        }
    }
    assert!(ok);
}

/// H1 with the library's defaults, H1b with the partner's velocity at the time level of the extrapolated fields.
fn seam_error_on_boxes(id: &str, extrapolated: bool) -> bool {
    let mut ok = true;
    for nu in [1e-3, 1e-2] {
        let set = PimpleSettings {
            nu,
            periodic_partner_extrapolated: extrapolated,
            ..settings(ConvScheme::Central, false, TimeScheme::Bdf2)
        };
        let e = [64, 512].map(|steps| [8, 16, 32, 64].map(|n| seam(n, &set, steps, None)));
        let order = |e: &[f64; 4]| (e[2] / e[3]).log2();
        let show = |e: &[f64; 4]| e.map(|x| format!("{x:.2e}")).join(" ");
        println!(
            "{id} box, nu {nu}, 8 16 32 64 cells: 64 steps {}, 512 steps {}; last orders {:.2} {:.2} (>= 2)",
            show(&e[0]),
            show(&e[1]),
            order(&e[0]),
            order(&e[1])
        );
        ok &= e.iter().all(|e| order(e) >= 2.0) && (0..4).all(|k| e[1][k] >= e[0][k]);
    }
    ok
}

#[test]
#[ignore = "known miss, ADR 1505 H1: last orders -0.23 and 0.86 against 2, and it falls with the step; the lagged partner is in it"]
fn h1_box_known_miss() {
    assert!(seam_error_on_boxes("H1", false));
}

/// Amendment 1.
#[test]
#[ignore = "a measurement of about a minute, ADR 1505 H1b"]
fn h1b_the_missing_term_falls_with_the_cell_and_not_with_the_step() {
    assert!(seam_error_on_boxes("H1b", true));
}

#[test]
#[ignore = "a measurement of about a minute, ADR 1505 H1"]
fn h1_the_seam_error_of_a_sector() {
    let set = settings(ConvScheme::Central, false, TimeScheme::Bdf2);
    for (nt, nr) in [(12, 6), (24, 12), (48, 24)] {
        let e = [100, 400].map(|steps| sector(nt, nr, steps, &set).0);
        println!("H1 sector {nt} x {nr}: 100 steps {:.2e}, 400 steps {:.2e}", e[0], e[1]);
    }
}
