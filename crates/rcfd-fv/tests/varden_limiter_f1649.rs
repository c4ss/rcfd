//! F-1649, ADR 1730, checks L3, L3x, L3t and L3u: the limited `linear_upwind` of the variable-density solver keeps its order on a
//! smooth flow. Inviscid gas at constant pressure moves in one direction; speed and temperature depend on the distance across it
//! only, an exact steady solution for any two profiles. Limits as registered before any code.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedGradient, FixedValue, Profile, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::gradient::Limiter;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{DensityScheme, IdealGas, Property, VarDensitySolver, VdSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::box_2d;
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::sync::Arc;

const P: f64 = 1e5;
/// Half a wave without an extremum (the square is 1.366 wide across the flow), and a full one.
const HALF: f64 = 2.0;
const FULL: f64 = 4.6;

/// Direction of the flow, 30 degrees to the x axis, and the direction across it.
fn axes() -> (Vec3, Vec3) {
    let (s, c) = (std::f64::consts::PI / 6.0).sin_cos();
    ([c, s, 0.0], [-s, c, 0.0])
}

/// Speed and temperature at `x`, and their derivatives across the flow.
fn exact(x: Vec3, wave: f64) -> ([f64; 2], [f64; 2]) {
    let (s, c) = (wave * (vec3::dot(x, axes().1) - 0.183)).sin_cos();
    let (u, t) = (20.0 * 0.3, 300.0 * 0.2);
    ([20.0 + u * s, 300.0 + t * s], [u * wave * c, t * wave * c])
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

/// Relative L2 errors of speed and temperature of the steady solution.
fn errors(mesh: Mesh, wave: f64, scheme: ConvScheme, limiter: Option<Limiter>) -> [f64; 2] {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (along, across) = axes();
    let mut u = VectorField::uniform("U", &geom, vec3::scale(along, 20.0));
    let mut p = ScalarField::uniform("p", &geom, P);
    let mut t = ScalarField::uniform("T", &geom, 300.0);
    for name in ["xmin", "xmax", "ymin", "ymax"] {
        let faces = geom.mesh.patch(name).unwrap().faces();
        let at = |f: usize| exact(geom.mesh.face_centres()[f], wave);
        if name.ends_with("min") {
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
    let (mut sum, mut all) = ([0.0; 2], 0.0);
    for (c, v) in geom.mesh.cell_volumes().iter().enumerate() {
        let want = exact(geom.mesh.cell_centres()[c], wave).0;
        let du = vec3::norm(vec3::sub(solver.u.values[c], vec3::scale(along, want[0]))) / 20.0;
        let dt = (solver.t.values[c] - want[1]) / 300.0;
        sum = [sum[0] + v * du * du, sum[1] + v * dt * dt];
        all += v;
    }
    let out = sum.map(|x| (x / all).sqrt());
    println!(
        "{} cells, wave {wave}, {scheme:?}, {limiter:?}: speed {:.3e}, temperature {:.3e}; {} iterations, residuals {:.1e} {:.1e}",
        geom.n_cells(),
        out[0],
        out[1],
        end.iteration,
        end.res_u,
        end.res_h
    );
    out
}

/// Orders of speed and temperature between 40 and 80 cells a side; the errors at 20 are printed.
fn orders(wave: f64, scheme: ConvScheme, limiter: Option<Limiter>) -> [f64; 2] {
    let e = [20, 40, 80].map(|n| errors(box_2d(n, n, 1.0, 1.0, false, false).unwrap(), wave, scheme, limiter));
    let order = [0, 1].map(|k| (e[1][k] / e[2][k]).log2());
    println!("  orders {:.2} and {:.2}", order[0], order[1]);
    order
}

const LIMITED: Option<Limiter> = Some(Limiter::BarthJespersen);

#[test]
fn l3_the_limited_scheme_is_of_second_order() {
    let _ = orders(HALF, ConvScheme::LinearUpwind, None);
    for (name, wave) in [("L3", HALF), ("L3x", FULL)] {
        let order = orders(wave, ConvScheme::LinearUpwind, LIMITED);
        assert!(order.iter().all(|&o| o >= 1.5), "{name}: {order:?}");
    }
}

#[test]
fn l3u_upwind_is_of_first_order() {
    let order = orders(HALF, ConvScheme::Upwind, None);
    assert!(order.iter().all(|&o| o <= 1.2), "{order:?}");
}

#[test]
fn l3t_on_triangles_the_limited_scheme_beats_upwind() {
    for n in [20, 40] {
        errors(triangles(n), HALF, ConvScheme::LinearUpwind, LIMITED);
    }
    errors(triangles(80), HALF, ConvScheme::LinearUpwind, None);
    let limited = errors(triangles(80), HALF, ConvScheme::LinearUpwind, LIMITED);
    let first = errors(triangles(80), HALF, ConvScheme::Upwind, None);
    for k in 0..2 {
        assert!(limited[k] <= 0.5 * first[k], "{limited:?} against {first:?}");
    }
}
