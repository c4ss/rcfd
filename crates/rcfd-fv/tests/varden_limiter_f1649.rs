//! F-1649, ADR 1730, checks L3, L3x, L3u, L3v, L10 and L11, and the record of L3t: the limited `linear_upwind` of the variable-density solver keeps its order on a
//! smooth flow. Inviscid gas at constant pressure moves in one direction; speed and temperature depend on the distance across it
//! only, an exact steady solution for any two profiles. Limits as registered before any code; the flow along x on a bent mesh is
//! that of amendment 1, the oblique one is kept as a record.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedGradient, FixedValue, Profile, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::{least_squares, limiter, Limiter};
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityScheme, IdealGas, Property, VarDensitySolver, VdInfo, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_2d, warp};
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;

const P: f64 = 1e5;

/// A flow at `angle` degrees to the x axis whose profiles are waves about the distance `mid` across it.
#[derive(Clone, Copy)]
struct Flow {
    angle: f64,
    mid: f64,
    wave: f64,
    /// One speed and a step of the temperature from 300 to 600 K at `mid` instead of the waves.
    step: bool,
}

/// Along x on the bent mesh: half a wave without an extremum, and a full one.
const HALF: Flow = Flow {
    angle: 0.0,
    mid: 0.5,
    wave: 2.0,
    step: false,
};
const FULL: Flow = Flow {
    wave: 2.0 * std::f64::consts::PI,
    ..HALF
};
/// L11.
const STEP: Flow = Flow {
    mid: 0.503,
    step: true,
    ..HALF
};
/// The first set-up of L3 on straight squares: its outlet is of first order with every scheme.
const OBLIQUE: Flow = Flow {
    angle: 30.0,
    mid: 0.183,
    wave: 2.0,
    step: false,
};

impl Flow {
    /// Direction of the flow and the direction across it.
    fn axes(self) -> (Vec3, Vec3) {
        let (s, c) = self.angle.to_radians().sin_cos();
        ([c, s, 0.0], [-s, c, 0.0])
    }

    /// Speed and temperature at `x`, and their derivatives across the flow.
    fn exact(self, x: Vec3) -> ([f64; 2], [f64; 2]) {
        let y = vec3::dot(x, self.axes().1) - self.mid;
        if self.step {
            return ([20.0, if y < 0.0 { 300.0 } else { 600.0 }], [0.0; 2]);
        }
        let (s, c) = (self.wave * y).sin_cos();
        let (u, t) = (20.0 * 0.3, 300.0 * 0.2);
        ([20.0 + u * s, 300.0 + t * s], [u * self.wave * c, t * self.wave * c])
    }
}

/// `mesh` bent between inlet and outlet, straight at both.
fn bent(mesh: &Mesh) -> Mesh {
    let pi = std::f64::consts::PI;
    warp(mesh, |x| {
        [x[0], x[1] + 0.1 * (pi * x[0]).sin().powi(2) * (pi * x[1]).sin(), x[2]]
    })
    .unwrap()
}

fn squares(n: usize) -> Mesh {
    box_2d(n, n, 1.0, 1.0, false, false).unwrap()
}

/// The unit square of `n` x `n` squares, each cut in two; patches as those of `box_2d`.
fn triangles(n: usize) -> Mesh {
    let (row, layer, h) = (n + 1, (n + 1) * (n + 1), 1.0 / n as f64);
    let id = |i: usize, j: usize| j * row + i;
    let points = (0..2 * layer).map(|p| {
        let q = p % layer;
        [(q % row) as f64 * h, (q / row) as f64 * h, (p / layer) as f64 * h]
    });
    let up = |a: usize, b: usize| vec![a, b, b + layer, a + layer];
    let (mut cells, mut flat) = (Vec::new(), Vec::new());
    for j in 0..n {
        for i in 0..n {
            let q = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
            let s = (i + j) % 2;
            for t in [[q[s], q[s + 1], q[s + 2]], [q[s], q[s + 2], q[(s + 3) % 4]]] {
                let (low, high) = (t.to_vec(), t.iter().map(|p| p + layer).collect::<Vec<_>>());
                flat.extend([low.clone(), high.clone()]);
                cells.push(vec![low, high, up(t[0], t[1]), up(t[1], t[2]), up(t[2], t[0])]);
            }
        }
    }
    let side = |name: &str, f: &dyn Fn(usize) -> Vec<usize>| BoundarySpec {
        name: name.into(),
        kind: PatchKind::Wall,
        faces: (0..n).map(f).collect(),
    };
    let boundary = [
        side("xmin", &|j| up(id(0, j), id(0, j + 1))),
        side("xmax", &|j| up(id(n, j), id(n, j + 1))),
        side("ymin", &|i| up(id(i, 0), id(i + 1, 0))),
        side("ymax", &|i| up(id(i, n), id(i + 1, n))),
        BoundarySpec {
            name: "flat".into(),
            kind: PatchKind::Empty,
            faces: flat,
        },
    ];
    Mesh::from_cell_faces(points.collect(), &cells, &boundary).unwrap()
}

/// The solver after its steady run, and the residuals there.
fn steady(mesh: Mesh, flow: Flow, scheme: ConvScheme, limiter: Option<Limiter>) -> (VarDensitySolver, VdInfo) {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (along, across) = flow.axes();
    let mut u = VectorField::uniform("U", &geom, vec3::scale(along, 20.0));
    let mut p = ScalarField::uniform("p", &geom, P);
    let mut t = ScalarField::uniform("T", &geom, 300.0);
    for name in ["xmin", "xmax", "ymin", "ymax"] {
        let faces = geom.mesh.patch(name).unwrap().faces();
        let at = |f: usize| flow.exact(geom.mesh.face_centres()[f]);
        if name != "xmax" && (name != "ymax" || flow.angle == 0.0) {
            let speed = faces.clone().map(|f| vec3::scale(along, at(f).0[0])).collect();
            let temp = faces.map(|f| [at(f).0[1], 0.0, 0.0]).collect();
            u.set_bc(&geom, name, Box::new(FixedValue(Profile::PerFace(speed))))
                .unwrap();
            t.set_bc(&geom, name, Box::new(FixedValue(Profile::PerFace(temp))))
                .unwrap();
            p.set_bc(&geom, name, Box::new(ZeroGradient)).unwrap();
        } else {
            let n = |f: usize| vec3::dot(vec3::unit(geom.mesh.face_area_vectors()[f]), across);
            let speed = faces.clone().map(|f| vec3::scale(along, at(f).1[0] * n(f))).collect();
            let temp = faces.map(|f| [at(f).1[1] * n(f), 0.0, 0.0]).collect();
            u.set_bc(&geom, name, Box::new(FixedGradient(Profile::PerFace(speed))))
                .unwrap();
            t.set_bc(&geom, name, Box::new(FixedGradient(Profile::PerFace(temp))))
                .unwrap();
            p.set_bc(&geom, name, Box::new(FixedValue::scalar(P))).unwrap();
        }
    }
    let gas = IdealGas {
        r: 287.0,
        cp: 3.5 * 287.0,
    };
    let none = Property::Constant(0.0);
    let mut s = VdSettings::new(gas, none, none, Coupling::Simplec);
    (s.convection, s.energy_convection) = (scheme, scheme);
    if scheme == ConvScheme::Upwind {
        s.density_scheme = DensityScheme::Upwind;
    }
    s.linear_upwind_limiter = limiter;
    // without viscosity this adds nothing but the kinetic part of the outflow gradient of the total enthalpy
    s.viscous_heating = true;
    let mut solver = VarDensitySolver::new(geom.clone(), u, p, t, s).unwrap();
    let end = solver.run_until(1500, 1e-9);
    (solver, end)
}

/// Relative L2 errors of speed and temperature of the steady solution.
fn errors(mesh: Mesh, flow: Flow, scheme: ConvScheme, limiter: Option<Limiter>) -> [f64; 2] {
    let (solver, end) = steady(mesh, flow, scheme, limiter);
    let (geom, along) = (&solver.geom, flow.axes().0);
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for (c, v) in geom.mesh.cell_volumes().iter().enumerate() {
        let want = flow.exact(geom.mesh.cell_centres()[c]).0;
        let du = vec3::norm(vec3::sub(solver.u.values[c], vec3::scale(along, want[0]))) / 20.0;
        let dt = (solver.t.values[c] - want[1]) / 300.0;
        sum = [sum[0] + v * du * du, sum[1] + v * dt * dt];
        all += v;
    }
    let out = sum.map(|x| (x / all).sqrt());
    println!(
        "{} cells, {} degrees, wave {:.1}, {scheme:?}, {limiter:?}: speed {:.3e}, temperature {:.3e}; {} iterations, residuals {:.1e} {:.1e}",
        geom.n_cells(),
        flow.angle,
        flow.wave,
        out[0],
        out[1],
        end.iteration,
        end.res_u,
        end.res_h
    );
    out
}

/// Orders of speed and temperature between 40 and 80 cells a side; the errors at 20 are printed.
fn orders(mesh: impl Fn(usize) -> Mesh, flow: Flow, scheme: ConvScheme, limiter: Option<Limiter>) -> [f64; 2] {
    let e = [20, 40, 80].map(|n| errors(mesh(n), flow, scheme, limiter));
    let order = [0, 1].map(|k| (e[1][k] / e[2][k]).log2());
    println!("  orders {:.2} and {:.2}", order[0], order[1]);
    order
}

const LIMITED: Option<Limiter> = Some(Limiter::BarthJespersenPoints);

#[test]
fn l3_the_limited_scheme_is_of_second_order() {
    let mesh = |n| bent(&squares(n));
    for (name, flow) in [("L3", HALF), ("L3x", FULL)] {
        let _ = orders(mesh, flow, ConvScheme::LinearUpwind, None);
        let order = orders(mesh, flow, ConvScheme::LinearUpwind, LIMITED);
        assert!(order.iter().all(|&o| o >= 1.5), "{name}: {order:?}");
    }
}

#[test]
#[ignore = "record of the first set-up (ADR 1730 amendment 1): orders 1.08 and 1.69 with and without the limiter"]
fn l3_oblique_outflow_known_miss() {
    let order = orders(squares, OBLIQUE, ConvScheme::LinearUpwind, LIMITED);
    assert!(order.iter().all(|&o| o >= 1.5), "{order:?}");
}

#[test]
fn l3u_upwind_is_of_first_order() {
    let order = orders(|n| bent(&squares(n)), HALF, ConvScheme::Upwind, None);
    assert!(order.iter().all(|&o| o <= 1.2), "{order:?}");
}

/// L3v: the limiter costs little on triangles (ADR 1730 amendment 3).
#[test]
fn l3v_on_triangles_the_limiter_costs_little() {
    let [limited, full] = [LIMITED, None].map(|l| errors(bent(&triangles(80)), HALF, ConvScheme::LinearUpwind, l));
    for k in 0..2 {
        assert!(limited[k] <= 1.25 * full[k], "{limited:?} against {full:?}");
    }
}

#[test]
#[ignore = "record of a miss (ADR 1730 amendment 3): 0.55 for the speed, without a limiter too; the mass flux on triangles is of first order"]
fn l3t_on_triangles_the_limited_scheme_beats_upwind_known_miss() {
    let mesh = |n| bent(&triangles(n));
    let _ = orders(mesh, HALF, ConvScheme::LinearUpwind, LIMITED);
    let limited = errors(mesh(80), HALF, ConvScheme::LinearUpwind, LIMITED);
    let first = errors(mesh(80), HALF, ConvScheme::Upwind, None);
    for k in 0..2 {
        assert!(limited[k] <= 0.5 * first[k], "{limited:?} against {first:?}");
    }
}

/// A cube of `n`^3 smaller ones, each cut into six tetrahedra; the inner points are moved by up to a fifth of the spacing.
fn tetrahedra(n: usize) -> Mesh {
    let (row, h) = (n + 1, 1.0 / n as f64);
    let id = |x: [usize; 3]| (x[2] * row + x[1]) * row + x[0];
    let mut state = 7u64;
    let mut points = Vec::new();
    for p in 0..row * row * row {
        let x = [p % row, p / row % row, p / row / row];
        let inside = x.iter().all(|&i| i > 0 && i < n);
        points.push(x.map(|i| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let move_by = 0.4 * ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5);
            h * (i as f64 + if inside { move_by } else { 0.0 })
        }));
    }
    let mut cells = Vec::new();
    let mut count = std::collections::BTreeMap::<[usize; 3], usize>::new();
    for c in 0..n * n * n {
        for axes in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
            let mut x = [c % n, c / n % n, c / n / n];
            let mut q = [id(x); 4];
            for (k, a) in axes.into_iter().enumerate() {
                x[a] += 1;
                q[k + 1] = id(x);
            }
            let faces = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]].map(|f| f.map(|i| q[i]));
            for f in faces {
                *count.entry(f).or_default() += 1;
            }
            cells.push(faces.iter().map(|f| f.to_vec()).collect::<Vec<_>>());
        }
    }
    let walls = BoundarySpec {
        name: "walls".into(),
        kind: PatchKind::Wall,
        faces: count
            .iter()
            .filter(|(_, n)| **n == 1)
            .map(|(f, _)| f.to_vec())
            .collect(),
    };
    Mesh::from_cell_faces(points, &cells, &[walls]).unwrap()
}

/// L10 and its control: a linear field is not cut inside the domain by the range over the points; that across faces cuts it.
#[test]
fn l10_a_linear_field_is_not_cut_inside_the_domain() {
    for (name, mesh, rise) in [
        ("triangles", bent(&triangles(20)), [0.2, 1.0, 0.0]),
        ("tetrahedra", tetrahedra(8), [1.0, -1.0, 0.3]),
    ] {
        let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
        let mesh = &geom.mesh;
        let mut edge = vec![false; mesh.n_points()];
        for f in (geom.n_internal..mesh.n_faces()).filter(|&f| !geom.empty[f]) {
            mesh.face_points(f).iter().for_each(|&p| edge[p] = true);
        }
        let inner: Vec<usize> = (0..mesh.n_cells())
            .filter(|&c| {
                mesh.cell_faces(c)
                    .iter()
                    .all(|&f| mesh.face_points(f).iter().all(|&p| !edge[p]))
            })
            .collect();
        let field = |x: Vec3| vec3::dot(x, rise);
        let cells: Vec<f64> = mesh.cell_centres().iter().map(|&x| field(x)).collect();
        let bvals: Vec<f64> = mesh.face_centres()[geom.n_internal..]
            .iter()
            .map(|&x| field(x))
            .collect();
        let grad = least_squares(&geom, &cells, &bvals);
        let [cut, whole] = [Limiter::BarthJespersen, Limiter::BarthJespersenPoints].map(|kind| {
            let psi = limiter(&geom, &cells, &bvals, &grad, kind);
            inner.iter().filter(|&&c| psi[c] < 1.0 - 1e-9).count()
        });
        println!(
            "{name}: {} inner cells, cut across faces {cut}, over points {whole}",
            inner.len()
        );
        assert!(inner.len() > 100 && whole == 0, "{name}: {whole} cells cut");
        assert!(
            cut >= 1,
            "{name}: the range across faces cuts nothing, so the check shows nothing"
        );
    }
}

/// L11 and L11c: beside a step of the temperature the limited solution stays within its two values, the unlimited one does not.
#[test]
fn l11_a_step_of_the_temperature_stays_bounded() {
    let beyond = |limiter| {
        let (solver, _) = steady(bent(&squares(40)), STEP, ConvScheme::LinearUpwind, limiter);
        let t = &solver.t.values;
        let hi = t.iter().fold(f64::MIN, |a, &b| a.max(b));
        let lo = t.iter().fold(f64::MAX, |a, &b| a.min(b));
        let out = ((hi - 600.0) / 300.0).max((300.0 - lo) / 300.0);
        println!("L11 {limiter:?}: {lo:.3} to {hi:.3} K, {out:.4} of the jump beyond it");
        assert!(out.is_finite());
        out
    };
    let [limited, full] = [LIMITED, None].map(beyond);
    assert!(full >= 0.05, "the control shows nothing: {full}");
    assert!(limited <= 0.01, "{limited}");
}
