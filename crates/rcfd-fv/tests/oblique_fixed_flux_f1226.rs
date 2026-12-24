//! F-1226 (ADR 1529): the laminar pipe flow of ADR 1192 on wedges whose symmetry planes are oblique to the axes, in the VOF
//! solver. Part A, why nr 16 diverges, is a printed record. Limits are those of ADR 1529.

use rcfd_fv::vof::{VofSettings, VofSolver};
use rcfd_fv::{FixedValue, FvGeometry, Profile, ScalarField, Symmetry, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use std::sync::Arc;

const R: f64 = 0.01;
const L: f64 = 0.1;
const NX: usize = 20;
const F_AXIS: f64 = 0.01;
const RHO: f64 = 1000.0;
const MU: f64 = 1.0;
const U: f64 = 0.01;
const DT: f64 = 0.01;
/// Pressure scale of the pipe flow (ADR 1193 amendment 1).
const DP: f64 = 8.0 * MU * U * L / (R * R);

/// The wedge between the angles `from` and `to` (degrees) about x, `nr` cells along the radius (ADR 1193's builder).
fn wedge(from: f64, to: f64, nr: usize) -> Arc<FvGeometry> {
    let g = [Grading::Uniform, Grading::Uniform, Grading::Uniform];
    let b = box_mesh([NX, nr, 1], [L, 1.0, 1.0], g).unwrap();
    let m = warp(&b, |p| {
        let r = R * (F_AXIS + (1.0 - F_AXIS) * p[1]);
        let (s, c) = (from + (to - from) * p[2]).to_radians().sin_cos();
        [p[0], r * c, r * s]
    });
    Arc::new(FvGeometry::new(Arc::new(m.unwrap())).unwrap())
}

fn thin(nr: usize) -> Arc<FvGeometry> {
    wedge(-1.0, 1.0, nr)
}

fn radius(c: [f64; 3]) -> f64 {
    c[1].hypot(c[2])
}

fn profile(c: [f64; 3]) -> [f64; 3] {
    [2.0 * U * (1.0 - (radius(c) / R).powi(2)), 0.0, 0.0]
}

/// Largest absolute value, infinite if any value is not finite.
fn largest(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| {
            if x.is_finite() {
                m.max(x.abs())
            } else {
                f64::INFINITY
            }
        },
    )
}

/// ADR 1192's pipe flow, ADR 1196's set-up. `exact_sides`: the side planes hold the exact velocity.
fn pipe(g: &Arc<FvGeometry>, exact_sides: bool, set: impl Fn(&mut VofSettings)) -> VofSolver {
    let mut u = VectorField::from_fn("U", g, profile);
    let on = |patch: &str| {
        let faces = g.mesh.patch(patch).unwrap().faces();
        Box::new(FixedValue(Profile::PerFace(
            faces.map(|f| profile(g.mesh.face_centres()[f])).collect(),
        )))
    };
    u.set_bc(g, "xmin", on("xmin")).unwrap();
    u.set_bc(g, "ymax", Box::new(FixedValue::vector([0.0; 3]))).unwrap();
    u.set_bc(g, "ymin", Box::new(Symmetry)).unwrap();
    for p in ["zmin", "zmax"] {
        if exact_sides {
            u.set_bc(g, p, on(p)).unwrap();
        } else {
            u.set_bc(g, p, Box::new(Symmetry)).unwrap();
        }
    }
    let mut p = ScalarField::uniform("p_rgh", g, 0.0);
    p.set_bc(g, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    let alpha = ScalarField::uniform("alpha", g, 1.0);
    let mut s = VofSettings::new([RHO, RHO], [MU, MU]);
    s.oblique_symmetry_flux = true;
    set(&mut s);
    VofSolver::new(g.clone(), u, p, alpha, s).unwrap()
}

struct Run {
    s: VofSolver,
    /// First step after which a value is not finite.
    bad: Option<usize>,
    /// Largest Courant number of the new flux.
    courant: f64,
}

impl Run {
    fn meets_w(&self) -> bool {
        self.bad.is_none() && self.courant <= 1.0
    }
    /// ADR 1192's `E(nr)`: largest error of the axial velocity over `2U` for `0.03 <= x <= 0.07`.
    fn error(&self) -> f64 {
        let cc = self.s.geom.mesh.cell_centres();
        let mid = |c: &usize| (0.03..=0.07).contains(&cc[*c][0]);
        largest(
            (0..cc.len())
                .filter(mid)
                .map(|c| (self.s.u.values[c][0] - profile(cc[c])[0]) / (2.0 * U)),
        )
    }
}

/// `n` steps of `dt`; stops after the first step with a value that is not finite.
fn march(mut s: VofSolver, dt: f64, n: usize, trace: usize) -> Run {
    let (mut bad, mut courant) = (None, 0.0f64);
    for k in 1..=n {
        s.step(dt).unwrap();
        courant = courant.max(largest([s.transport.courant(&s.phi, dt)]));
        if k <= trace {
            let cc = s.geom.mesh.cell_centres();
            let ur = |c: usize| (s.u.values[c][1] * cc[c][1] + s.u.values[c][2] * cc[c][2]) / radius(cc[c]);
            let (c, v) = (0..cc.len()).fold((0, 0.0f64), |m, c| if ur(c).abs() > m.1 { (c, ur(c).abs()) } else { m });
            println!(
                "    step {k}: largest radial velocity / 2U {:.3e} in column {}, row {}",
                v / (2.0 * U),
                c % NX,
                c / NX
            );
        }
        let ok = s.u.values.iter().flatten().chain(&s.p).all(|x| x.is_finite());
        if !ok {
            bad = Some(k);
            break;
        }
    }
    Run { s, bad, courant }
}

/// The run without a limit on the phase-fraction sub-steps: with equal phases they change nothing (ADR 1193).
fn inert(mut s: VofSolver) -> VofSolver {
    s.transport.courant_max = f64::INFINITY;
    s
}

fn turned_back(v: [f64; 3], deg: f64) -> [f64; 3] {
    let (s, c) = (-deg).to_radians().sin_cos();
    [v[0], c * v[1] - s * v[2], s * v[1] + c * v[2]]
}

/// ADR 1193 A2-d: `(D_u, D_p)` of the quarter wedge turned by -45 degrees against the aligned one.
fn rotation(set: impl Fn(&mut VofSettings) + Copy) -> (Run, f64, f64) {
    let a = march(inert(pipe(&wedge(0.0, 90.0, 8), false, set)), DT, 200, 0);
    let b = march(inert(pipe(&wedge(-45.0, 45.0, 8), false, set)), DT, 200, 0);
    let (ca, cb) = (a.s.geom.mesh.cell_centres(), b.s.geom.mesh.cell_centres());
    let gap = |x: &[[f64; 3]], y: &[[f64; 3]]| {
        largest(x.iter().zip(y).flat_map(|(x, y)| {
            let y = turned_back(*y, -45.0);
            [0, 1, 2].map(|k| x[k] - y[k])
        }))
    };
    assert!(gap(ca, cb) <= 1e-12 * R, "the cells do not correspond");
    let du = gap(&a.s.u.values, &b.s.u.values) / (2.0 * U);
    let dp = largest(a.s.p.iter().zip(&b.s.p).map(|(x, y)| x - y)) / DP;
    (b, du, dp)
}

fn both(s: &mut VofSettings) {
    s.per_component_rau = true;
}

fn both_and_t(s: &mut VofSettings) {
    s.per_component_rau = true;
    s.full_viscous_stress = false;
}

#[test]
#[ignore = "part A of ADR 1529, a printed record: one switch at a time at nr 16"]
fn a_why_nr_16_diverges() {
    type Set = fn(&mut VofSettings);
    let rows: [(&str, usize, bool, f64, usize, usize, Set); 9] = [
        ("B", 16, false, DT, 200, 20, both),
        ("T", 16, false, DT, 200, 20, both_and_t),
        ("C6", 16, false, DT, 200, 0, |s| {
            both(s);
            s.n_correctors = 6;
        }),
        ("C12", 16, false, DT, 200, 0, |s| {
            both(s);
            s.n_correctors = 12;
        }),
        ("O5", 16, false, DT, 200, 0, |s| {
            both(s);
            (s.n_outer, s.alpha_u, s.alpha_p) = (5, 1.0, 1.0);
        }),
        ("D", 16, false, DT / 4.0, 800, 0, both),
        ("S", 16, true, DT, 200, 0, both),
        ("M", 16, false, DT, 200, 0, |s| {
            both(s);
            s.ddt_correction = false;
        }),
        ("T32", 32, false, DT, 200, 0, both_and_t),
    ];
    for (name, nr, exact_sides, dt, n, trace, set) in rows {
        let r = march(inert(pipe(&thin(nr), exact_sides, set)), dt, n, trace);
        println!(
            "{name} nr {nr}: first non-finite step {:?}, largest Courant number {:.4e}, E {:.4e}, W {}",
            r.bad,
            r.courant,
            r.error(),
            if r.meets_w() { "met" } else { "MISSED" }
        );
    }
    let t8 = march(inert(pipe(&thin(8), false, both_and_t)), DT, 200, 0);
    println!("T nr 8: {:?}, Courant {:.4e}, E {:.4e}", t8.bad, t8.courant, t8.error());
}

#[test]
#[ignore = "part A of ADR 1529, a printed record: the rotation residual with per_component_rau"]
fn a_rotation_residual_of_the_settings_at_hand() {
    for (name, set) in [("R", both as fn(&mut VofSettings)), ("RT", both_and_t)] {
        let (r, du, dp) = rotation(set);
        println!(
            "{name}: D_u {du:.4e}, D_p {dp:.4e}; turned: {:?}, Courant {:.4e}",
            r.bad, r.courant
        );
    }
}
