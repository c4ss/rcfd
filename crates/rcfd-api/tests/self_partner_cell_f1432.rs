//! F-1432 (ADR 1557): with `solver.periodic_partner = "implicit"` a cell that is its own rotational partner takes its turned velocity
//! at the new level, so with one outer iteration the part equals the whole. R3: a quarter of a box, with such a cell at its axis (the
//! flow and limit of ADR 1544 R3). W1, W2: a sector of one cell around, where every cell is one, also with the central convection in
//! the matrix.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{annulus_sector, box_mesh, cylinder_ogrid, warp, Grading};
use rcfd_mesh::Mesh;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

/// Cells around the annulus and across it.
const AROUND: usize = 24;
const ACROSS: usize = 12;

/// The solver settings of a case with these lines.
fn settings(solver: &str) -> PimpleSettings {
    let text = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\nperiodic_x = true\n[physics]\nnu = 1e-3\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n\
         [solver]\nalgorithm = \"piso\"\ntime_scheme = \"bdf2\"\ndt = 0.01\nend_time = 1.0\nperiodic_ddt_correction = true\n\
         momentum_rel_tol = 1e-13\nmomentum_max_iter = 5000\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\npressure_max_iter = 5000\n{solver}"
    );
    let sim = Simulation::new(&Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:#?}")));
    let sim = sim.unwrap_or_else(|d| panic!("{d:#?}"));
    sim.pimple_solver().unwrap().settings.clone()
}

/// The flow from `start`, at rest at `walls`, after `steps` of `dt`, and the speed at the start.
fn run(
    m: Mesh,
    walls: &[&str],
    set: &PimpleSettings,
    start: fn(Vec3) -> Vec3,
    steps: usize,
    dt: f64,
) -> (PimpleSolver, f64) {
    let g = Arc::new(FvGeometry::new(Arc::new(m)).unwrap());
    let mut u = VectorField::from_fn("U", &g, start);
    for w in walls {
        u.set_bc(&g, w, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    let top = u.values.iter().map(|v| vec3::norm(*v)).fold(0.0, f64::max);
    let mut s = PimpleSolver::new(g.clone(), u, ScalarField::uniform("p", &g, 0.0), set.clone());
    for _ in 0..steps {
        s.step(dt);
    }
    assert!(s.diverged.is_none());
    (s, top)
}

/// The largest velocity difference of a part from the same cells of the whole.
fn apart(part: &PimpleSolver, whole: &PimpleSolver) -> f64 {
    let centres = whole.geom.mesh.cell_centres();
    let d = part.geom.mesh.cell_centres().iter().zip(&part.u.values).map(|(x, v)| {
        let i = (0..centres.len()).find(|&i| vec3::norm(vec3::sub(centres[i], *x)) < 1e-9);
        vec3::norm(vec3::sub(*v, whole.u.values[i.expect("no such cell")]))
    });
    d.fold(0.0, |w: f64, x| if x.is_nan() { f64::INFINITY } else { w.max(x) })
}

/// The swirl `8 (r - 1)(1.5 - r)`, whose largest speed is 0.5.
fn swirl(x: Vec3) -> Vec3 {
    let r = x[0].hypot(x[1]);
    let v = 8.0 * (r - 1.0) * (1.5 - r) / r;
    [-v * x[1], v * x[0], 0.0]
}

/// A sector of one cell around against the annulus, over the start speed.
fn from_annulus(set: &PimpleSettings) -> f64 {
    let dt = 0.6 * TAU / AROUND as f64 / 0.5;
    let m = annulus_sector(1, ACROSS, 1.0, 1.5, TAU / AROUND as f64, Grading::Uniform, 0.1).unwrap();
    let (a, _) = run(m, &["inner", "outer"], set, swirl, 100, dt);
    let m = cylinder_ogrid(AROUND, ACROSS, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
    let (f, top) = run(m, &["cylinder", "farfield"], set, swirl, 100, dt);
    apart(&a, &f) / top
}

/// A swirl in the box of side 2 about the origin that is the same after a quarter turn (ADR 1544 R3): the stream function
/// `(1 - x^2)^2 (1 - y^2)^2 (1 + 2 x y (x^2 - y^2))`.
fn quarter_swirl([x, y, _]: Vec3) -> Vec3 {
    let (a, b) = ((1.0 - x * x).powi(2), (1.0 - y * y).powi(2));
    let (da, db) = (-4.0 * x * (1.0 - x * x), -4.0 * y * (1.0 - y * y));
    let h = 1.0 + 2.0 * x * y * (x * x - y * y);
    let (hx, hy) = (6.0 * x * x * y - 2.0 * y.powi(3), 2.0 * x.powi(3) - 6.0 * x * y * y);
    [a * (db * h + b * hy), -b * (da * h + a * hx), 0.0]
}

/// A quarter of the box between a rotational pair against the whole box, over the start speed.
fn from_box(set: &PimpleSettings) -> f64 {
    let n = 16;
    let start = |m: &Mesh| {
        m.cell_centres()
            .iter()
            .map(|x| vec3::norm(quarter_swirl(*x)))
            .fold(0.0, f64::max)
    };
    let whole = box_mesh([2 * n, 2 * n, 1], [2.0, 2.0, 0.1], [Grading::Uniform; 3]).unwrap();
    let whole = warp(&whole, |x| [x[0] - 1.0, x[1] - 1.0, x[2]]).unwrap();
    let mut part = box_mesh([n, n, 1], [1.0, 1.0, 0.1], [Grading::Uniform; 3]).unwrap();
    // the plane y = 0 turned by 90 degrees about z is the plane x = 0
    part.set_periodic_rotation("ymin", "xmin", vec3::ZERO, [0.0, 0.0, 1.0], FRAC_PI_2)
        .unwrap();
    let dt = 0.6 / n as f64 / start(&whole);
    let (q, _) = run(part, &["xmax", "ymax"], set, quarter_swirl, 50, dt);
    let (f, top) = run(whole, &["xmin", "xmax", "ymin", "ymax"], set, quarter_swirl, 50, dt);
    apart(&q, &f) / top
}

fn check(id: &str, of: fn(&PimpleSettings) -> f64, scheme: &str) {
    let of = |partner: &str| of(&settings(&format!("{scheme}periodic_partner = \"{partner}\"\n")));
    let (lagged, implicit) = (of("lagged"), of("implicit"));
    println!("{id}: lagged {lagged:.2e} (>= 1e-6), implicit {implicit:.2e} (<= 1e-10)");
    assert!(lagged >= 1e-6 && implicit <= 1e-10);
}

#[test]
fn r3_a_quarter_box_is_the_whole_box() {
    check("R3", from_box, "periodic_scheme = \"internal\"\n");
}

#[test]
fn w1_a_sector_of_one_cell_around_is_the_annulus() {
    check(
        "W1",
        from_annulus,
        "convection = \"linear_upwind\"\nperiodic_scheme = \"internal\"\n",
    );
}

#[test]
fn w2_also_with_the_central_convection_in_the_matrix() {
    check(
        "W2",
        from_annulus,
        "convection = \"central\"\ncentral_implicit = true\n",
    );
}
