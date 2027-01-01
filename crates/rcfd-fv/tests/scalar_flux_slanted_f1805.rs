//! F-1805, ADR 1861: the flux report of a scalar is the flux of the equation that was solved, on slanted cells too. Rows F1 to F5 and
//! their limits are those of the registration.

mod tetrahedra_box;

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::diffusion::{BoundaryGradient, GradientOptions};
use rcfd_fv::gradient::Limiter;
use rcfd_fv::scalar::{boundary_flux, PatchFlux, ScalarTransport};
use rcfd_fv::{FvGeometry, ScalarField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::BTreeMap;
use std::sync::Arc;

const D: f64 = 0.3;

/// A scalar on `mesh` that is `value` on every face of `sides` and has no slope on the others.
fn scalar(mesh: Mesh, sides: &[&str], value: fn(Vec3) -> f64) -> ScalarTransport {
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let mut s = ScalarField::from_fn("s", &geom, value);
    for side in sides {
        let centres = geom.mesh.face_centres();
        let faces = geom.mesh.patch(side).unwrap().faces();
        let given = faces.map(|f| [value(centres[f]), 0.0, 0.0]).collect();
        s.set_bc(&geom, side, Box::new(FixedValue(Profile::PerFace(given))))
            .unwrap();
    }
    ScalarTransport::new(geom, s, D)
}

/// Flux of the uniform velocity `u` through every face.
fn uniform(t: &ScalarTransport, u: Vec3) -> Vec<f64> {
    t.geom
        .mesh
        .face_area_vectors()
        .iter()
        .map(|s| vec3::dot(*s, u))
        .collect()
}

fn straight(t: &ScalarTransport, phi: &[f64]) -> Vec<PatchFlux> {
    boundary_flux(&t.geom, phi, &vec![D; t.geom.mesh.n_faces()], &t.field)
}

const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

#[test]
fn f1_a_linear_value_gives_the_exact_flux() {
    let t = scalar(tetrahedra_box::tetrahedra(4), &SIDES, |x| {
        1.0 + 2.0 * x[0] - 3.0 * x[1] + 5.0 * x[2]
    });
    let phi = uniform(&t, [0.0; 3]);
    let exact = [2.0, -2.0, -3.0, 3.0, 5.0, -5.0].map(|g| D * g);
    for (flux, before) in t.boundary_flux(&phi).iter().zip(straight(&t, &phi)) {
        let i = SIDES.iter().position(|s| *s == flux.patch).unwrap();
        let off = (flux.diffusive - exact[i]).abs() / (5.0 * D);
        println!(
            "F1 {}: {:.12} of {:.12}, {:.6} before",
            flux.patch, flux.diffusive, exact[i], before.diffusive
        );
        assert!(off <= 1e-10, "{}: {off:e}", flux.patch);
    }
}

/// The box with a source and a flow, solved: net flux out minus source with the report and with the flux of before, over the scale.
fn balance(scheme: ConvScheme, gradient: Option<GradientOptions>) -> [f64; 2] {
    let mut t = scalar(tetrahedra_box::tetrahedra(4), &SIDES, |x| {
        (3.0 * x[0]).sin() + x[1] * x[1] - (4.0 * x[2] * x[1]).cos()
    });
    (t.convection, t.gradient) = (scheme, gradient);
    let source: Vec<f64> = t.geom.mesh.cell_centres().iter().map(|x| 2.0 + 3.0 * x[0]).collect();
    t.source = Some(source.clone());
    let phi = uniform(&t, [1.0, 0.5, -0.25]);
    let mut left = 1.0;
    for _ in 0..2000 {
        left = t.iterate(&phi);
        if left < 1e-12 {
            break;
        }
    }
    let scale = t.flux_scale(&phi);
    let given: f64 = source.iter().zip(t.geom.mesh.cell_volumes()).map(|(s, v)| s * v).sum();
    let before = straight(&t, &phi).iter().map(PatchFlux::total).sum::<f64>() - given;
    let off = [t.imbalance(&phi), before].map(|q| q.abs() / scale);
    println!(
        "{scheme:?} {gradient:?}: residual {left:.1e}, off by {:.2e}, before {:.2e}",
        off[0], off[1]
    );
    off
}

#[test]
fn f2_the_fluxes_of_all_sides_are_the_source() {
    let [now, before] = balance(ConvScheme::LinearUpwind, None);
    assert!(now <= 1e-9, "F2: {now:e}");
    assert!(before >= 1e-4, "F2c: {before:e}");
}

#[test]
fn f3_also_with_the_options_of_the_gradient() {
    let d = GradientOptions::default();
    let with = |o| balance(ConvScheme::LinearUpwind, Some(o))[0];
    let corrected = with(GradientOptions {
        boundary: BoundaryGradient::Corrected,
        ..d
    });
    let dropped = with(GradientOptions {
        boundary: BoundaryGradient::Dropped,
        ..d
    });
    let limited = with(GradientOptions {
        secondary_limiter: Some(Limiter::BarthJespersen),
        ..d
    });
    let [upwind, same] = balance(ConvScheme::Upwind, None);
    assert_eq!(upwind, same);
    for off in [corrected, dropped, limited, upwind] {
        assert!(off <= 1e-9, "F3: {off:e}");
    }
}

/// `n` x `n` squares cut into two wedges, in four layers from `wall` (z = 0) to `top`, leaning by `lean` along x per height.
fn wedges(n: usize, lean: f64) -> Mesh {
    let (m, layers) = (n + 1, 4);
    let id = |i: usize, j: usize, k: usize| i + m * (j + m * k);
    let points: Vec<Vec3> = (0..m * m * (layers + 1))
        .map(|q| {
            let [i, j, k] = [q % m, q / m % m, q / (m * m)].map(|a| a as f64);
            let z = 0.05 * k;
            [i / n as f64 + lean * z, j / n as f64, z]
        })
        .collect();
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for q in 0..n * n * layers {
        let (i, j, k) = (q % n, q / n % n, q / (n * n));
        for [a, b, c] in [[(0, 0), (1, 0), (1, 1)], [(0, 0), (1, 1), (0, 1)]] {
            let low = [a, b, c].map(|(x, y)| id(i + x, j + y, k));
            let high = low.map(|p| p + m * m);
            let side = |x: usize, y: usize| vec![low[x], low[y], high[y], high[x]];
            cells.push(vec![low.to_vec(), high.to_vec(), side(0, 1), side(1, 2), side(2, 0)]);
        }
    }
    let mut seen: BTreeMap<Vec<usize>, (usize, Vec<usize>)> = BTreeMap::new();
    for f in cells.iter().flatten() {
        let mut key = f.clone();
        key.sort_unstable();
        seen.entry(key).or_insert((0, f.clone())).0 += 1;
    }
    let mut sides: [Vec<Vec<usize>>; 3] = Default::default();
    for (key, (count, face)) in seen {
        let level = |k: usize| key.iter().all(|p| p / (m * m) == k);
        if count == 1 {
            sides[if level(0) { 0 } else { 1 + usize::from(!level(layers)) }].push(face);
        }
    }
    let sides: Vec<BoundarySpec> = ["wall", "top", "sides"]
        .into_iter()
        .zip(sides)
        .map(|(name, faces)| BoundarySpec {
            name: name.into(),
            kind: PatchKind::Wall,
            faces,
        })
        .collect();
    Mesh::from_cell_faces(points, &cells, &sides).unwrap()
}

fn height(x: Vec3) -> f64 {
    if x[2] < 1e-9 {
        0.0
    } else {
        1.0 + (3.0 * x[0]).sin() * x[1]
    }
}

fn solved(mesh: Mesh, sides: &[&str]) -> (ScalarTransport, Vec<f64>) {
    let mut t = scalar(mesh, sides, height);
    let phi = uniform(&t, [0.0; 3]);
    (0..200).for_each(|_| {
        t.iterate(&phi);
    });
    (t, phi)
}

#[test]
fn f4_cells_square_on_the_wall_keep_every_bit() {
    let brick = box_mesh([5, 4, 3], [1.0, 1.0, 0.2], [Grading::Uniform; 3]).unwrap();
    let names: Vec<String> = brick.patches().iter().map(|p| p.name.clone()).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    for (mesh, sides) in [(wedges(5, 0.0), &["wall", "top"][..]), (brick, &names[..])] {
        let (t, phi) = solved(mesh, sides);
        let bits = |v: Vec<PatchFlux>| v.iter().map(|p| p.diffusive.to_bits()).collect::<Vec<_>>();
        let now = t.boundary_flux(&phi);
        println!("F4: {}", now[0].diffusive);
        assert!(now[0].diffusive.abs() > 1e-3);
        assert_eq!(bits(now), bits(straight(&t, &phi)));
    }
}

#[test]
fn f5_a_leaning_layer() {
    let (t, phi) = solved(wedges(5, 20f64.to_radians().tan()), &["wall", "top"]);
    for (now, before) in t.boundary_flux(&phi).iter().zip(straight(&t, &phi)) {
        println!(
            "F5 {}: {:.9}, {:.9} before, {:+.3} %",
            now.patch,
            now.diffusive,
            before.diffusive,
            100.0 * (now.diffusive / before.diffusive - 1.0)
        );
    }
    println!("F5: off by {:.2e} of the scale", t.imbalance(&phi) / t.flux_scale(&phi));
    assert!(t.imbalance(&phi).abs() <= 1e-9 * t.flux_scale(&phi));
}
