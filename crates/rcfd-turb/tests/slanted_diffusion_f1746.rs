//! F-1746, ADR 1802: the diffusion of the turbulence quantities on slanted cells. Rows M1, M1c, M2, M3 and B3 with the limits of the
//! registration. Without flow and far from walls each model has an exact solution in `s = 1 + n.x` with an oblique `n`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::field::ScalarField;
use rcfd_fv::gradient::{green_gauss, least_squares};
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use rcfd_turb::{KEpsilon, KEpsilonVariant, KOmegaSst, KOmegaWilcox, SpalartAllmaras};
use std::sync::Arc;

const NU: f64 = 1e-6;
const MODELS: [&str; 4] = ["k-epsilon", "SST", "Wilcox", "Spalart-Allmaras"];

/// The unit cube of `n` bricks a side, each cut into six tetrahedra and the inner points moved by up to a tenth of a cell, or left
/// whole. The models want a wall: a single cell a million sides away carries it, last in the list, so the cube is far from walls.
fn cube(n: usize, cut: bool) -> Arc<FvGeometry> {
    let id = |a: [usize; 3]| a[0] + (n + 1) * (a[1] + (n + 1) * a[2]);
    let mut seed = 1u64;
    let mut shift = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        0.1 * (2.0 * (seed >> 11) as f64 / (1u64 << 53) as f64 - 1.0)
    };
    let (mut points, mut cells, mut sides) = (Vec::new(), Vec::new(), Vec::new());
    for p in 0..(n + 1).pow(3) {
        let at = [p % (n + 1), p / (n + 1) % (n + 1), p / (n + 1).pow(2)];
        let inner = cut && at.iter().all(|&i| i > 0 && i < n);
        points.push(at.map(|i| (i as f64 + if inner { shift() } else { 0.0 }) / n as f64));
    }
    let tet = |t: [usize; 4]| [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]].map(|f| f.map(|i| t[i]).to_vec());
    for p in 0..n.pow(3) {
        let at = [p % n, p / n % n, p / n.pow(2)];
        let corner = |a: [usize; 3]| id([at[0] + a[0], at[1] + a[1], at[2] + a[2]]);
        // the side of the brick normal to `d`, at its start or its end
        let side = |d: usize, end: usize| {
            [[0, 0], [1, 0], [1, 1], [0, 1]].map(|[u, v]| {
                let mut a = [end; 3];
                (a[(d + 1) % 3], a[(d + 2) % 3]) = (u, v);
                corner(a)
            })
        };
        if cut {
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let mut a = [0; 3];
                let mut t = [corner(a); 4];
                for (i, d) in order.into_iter().enumerate() {
                    a[d] = 1;
                    t[i + 1] = corner(a);
                }
                cells.push(tet(t).to_vec());
            }
        } else {
            cells.push((0..6).map(|s| side(s / 2, s % 2).to_vec()).collect());
        }
        for d in 0..3 {
            for end in [0, 1] {
                if at[d] + end != end * n {
                    continue;
                }
                let q = side(d, end);
                if cut {
                    sides.push(vec![q[0], q[1], q[2]]);
                    sides.push(vec![q[0], q[2], q[3]]);
                } else {
                    sides.push(q.to_vec());
                }
            }
        }
    }
    let m = points.len();
    points.extend([[1e6, 0.0, 0.0], [1e6 + 1.0, 0.0, 0.0], [1e6, 1.0, 0.0], [1e6, 0.0, 1.0]]);
    let far = tet([m, m + 1, m + 2, m + 3]).to_vec();
    cells.push(far.clone());
    let patch = |name: &str, kind, faces| BoundarySpec {
        name: name.into(),
        kind,
        faces,
    };
    let spec = [
        patch("sides", PatchKind::Generic, sides),
        patch("wall", PatchKind::Wall, far),
    ];
    let g = FvGeometry::new(Arc::new(Mesh::from_cell_faces(points, &cells, &spec).unwrap())).unwrap();
    assert_eq!(g.mesh.patches().len(), 2, "a side of the cube has no patch");
    Arc::new(g)
}

/// A model, and the exact values of its quantities as `factor s^power + shift`.
enum Model {
    Ke(KEpsilon),
    Sst(KOmegaSst),
    Wilcox(KOmegaWilcox),
    Sa(SpalartAllmaras),
}

fn exact(model: &str) -> Vec<(&'static str, [f64; 3])> {
    let two = |second, a: f64, factor: f64, power: f64| vec![("k", [1.0, a, 0.0]), (second, [factor, power, 0.0])];
    match model {
        "k-epsilon" => two("epsilon", -4.974496, 1.827747, 1.5 * -4.974496 - 1.0),
        "SST" => two("omega", 0.2831454, 1.155936, 0.2831454 / 2.0 - 1.0),
        "Wilcox" => two("omega", 0.5086636, 1.608536, 0.5086636 / 2.0 - 1.0),
        _ => vec![("nuTilda", [1.0, 1.0 / 2.622, -NU])],
    }
}

fn at(x: Vec3, e: [f64; 3]) -> f64 {
    e[0] * (1.0 + (x[0] + 2.0 * x[1] + 2.0 * x[2]) / 3.0).powf(e[1]) + e[2]
}

impl Model {
    /// `start` times the exact values in the cells, the exact values on the sides of the cube.
    fn new(name: &str, g: &Arc<FvGeometry>, always: bool, start: f64) -> Model {
        let (c, w) = (g.clone(), ["wall"]);
        let mut model = match name {
            "k-epsilon" => {
                let mut m = KEpsilon::new(KEpsilonVariant::Standard, c, NU, &w, 1.0, 1.0).unwrap();
                (m.slanted_diffusion, m.convection) = (always, ConvScheme::Upwind);
                Model::Ke(m)
            }
            "SST" => {
                let mut m = KOmegaSst::new(c, NU, &w, 1.0, 1.0).unwrap();
                (m.slanted_diffusion, m.convection) = (always, ConvScheme::Upwind);
                Model::Sst(m)
            }
            "Wilcox" => {
                let mut m = KOmegaWilcox::new(c, NU, &w, 1.0, 1.0).unwrap();
                (m.slanted_diffusion, m.convection) = (always, ConvScheme::Upwind);
                Model::Wilcox(m)
            }
            _ => {
                let mut m = SpalartAllmaras::new(c, NU, &w, 1.0).unwrap();
                (m.slanted_diffusion, m.convection) = (always, ConvScheme::Upwind);
                Model::Sa(m)
            }
        };
        let faces = g.mesh.patch("sides").unwrap().faces();
        let cube = g.n_cells() - 1;
        for (i, (_, e)) in exact(name).into_iter().enumerate() {
            let given = faces
                .clone()
                .map(|f| [at(g.mesh.face_centres()[f], e), 0.0, 0.0])
                .collect();
            let field = model.field(i);
            field
                .set_bc(g, "sides", Box::new(FixedValue(Profile::PerFace(given))))
                .unwrap();
            for (v, x) in field.values[..cube].iter_mut().zip(g.mesh.cell_centres()) {
                *v = start * at(*x, e);
            }
        }
        // the eddy viscosity of the start
        let [a, b] = [0, 1].map(|i| model.field(i).values.clone());
        let of = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(&b).map(|(a, b)| f(*a, *b)).collect::<Vec<f64>>();
        match &mut model {
            Model::Ke(m) => m.nut = of(&|k, e| 0.09 * k * k / e),
            Model::Sst(m) => m.nut = of(&|k, w| k / w),
            Model::Wilcox(m) => m.nut = of(&|k, w| k / w),
            Model::Sa(m) => m.nut = a,
        }
        model
    }

    fn field(&mut self, i: usize) -> &mut ScalarField {
        match (self, i) {
            (Model::Ke(m), 0) => &mut m.k,
            (Model::Ke(m), _) => &mut m.eps,
            (Model::Sst(m), 0) => &mut m.k,
            (Model::Sst(m), _) => &mut m.omega,
            (Model::Wilcox(m), 0) => &mut m.k,
            (Model::Wilcox(m), _) => &mut m.omega,
            (Model::Sa(m), _) => &mut m.nutilde,
        }
    }

    fn update(&mut self, u: &VectorField, phi: &[f64]) {
        match self {
            Model::Ke(m) => m.update(u, phi),
            Model::Sst(m) => m.update(u, phi),
            Model::Wilcox(m) => m.update(u, phi),
            Model::Sa(m) => m.update(u, phi),
        };
    }

    /// The smallest value the model allows its quantity.
    fn floor(&self, i: usize) -> f64 {
        match (self, i) {
            (Model::Ke(_), _) | (Model::Sst(_), 1) => 1e-10,
            (Model::Sst(_), _) => 1e-12,
            (Model::Wilcox(_), _) => 1e-30,
            (Model::Sa(_), _) => 0.0,
        }
    }
}

/// The settled values of each quantity in the cube and how often a cell stood on the floor of the model on the way.
fn settle(name: &str, g: &Arc<FvGeometry>, always: bool, start: f64, tolerance: f64) -> (Vec<Vec<f64>>, usize) {
    let mut m = Model::new(name, g, always, start);
    let (u, phi) = (VectorField::uniform("U", g, [0.0; 3]), vec![0.0; g.mesh.n_faces()]);
    let (cube, count) = (g.n_cells() - 1, exact(name).len());
    let mut now: Vec<Vec<f64>> = (0..count).map(|i| m.field(i).values[..cube].to_vec()).collect();
    let mut floored = 0;
    for iteration in 1..=5000 {
        m.update(&u, &phi);
        let mut change: f64 = 0.0;
        for (i, old) in now.iter_mut().enumerate() {
            let floor = m.floor(i);
            for (o, v) in old.iter_mut().zip(&m.field(i).values[..cube]) {
                change = change.max((v - *o).abs() / v.abs());
                floored += usize::from(*v <= floor);
                *o = *v;
            }
        }
        if change <= tolerance {
            println!("{name}: {cube} cells, always {always}, start {start:e}: {iteration} iterations");
            return (now, floored);
        }
    }
    panic!("{name}: {cube} cells, always {always}, start {start:e}: not settled");
}

/// Root mean square error of each quantity over the root mean square of the exact values.
fn errors(name: &str, g: &Arc<FvGeometry>, always: bool) -> Vec<f64> {
    let found = settle(name, g, always, 1.0, 1e-9).0;
    let one = |(values, (_, e)): (&Vec<f64>, (&str, [f64; 3]))| {
        let (mut off, mut all) = (0.0, 0.0);
        for (v, x) in values.iter().zip(g.mesh.cell_centres()) {
            let right = at(*x, e);
            off += (v - right).powi(2);
            all += right * right;
        }
        (off / all).sqrt()
    };
    found.iter().zip(exact(name)).map(one).collect()
}

/// M1, M1c and M2 for one model.
fn order(name: &str) {
    let meshes = [6, 12, 24].map(|n| cube(n, true));
    let of = |always| meshes.each_ref().map(|g| errors(name, g, always));
    let (with, without) = (of(true), of(false));
    let mut missed = Vec::new();
    for (i, (what, e)) in exact(name).into_iter().enumerate() {
        let order = |s: &[Vec<f64>; 3]| (s[1][i] / s[2][i]).log2();
        let (new, old, ratio) = (order(&with), order(&without), with[2][i] / without[2][i]);
        let list = |s: &[Vec<f64>; 3]| s.each_ref().map(|v| format!("{:.3e}", v[i])).join(" ");
        println!(
            "M1 {name} {what}: always {} order {new:.2}; by_scheme {} order {old:.2}; ratio {ratio:.3}",
            list(&with),
            list(&without)
        );
        // not judged: the two gradients of the exact values, for the terms of the models that take one
        for (g, n) in meshes.iter().zip([6, 12, 24]) {
            let values: Vec<f64> = g.mesh.cell_centres().iter().map(|x| at(*x, e)).collect();
            let sides: Vec<f64> = g.mesh.face_centres()[g.n_internal..]
                .iter()
                .map(|x| at(*x, e))
                .collect();
            let off = |grad: Vec<Vec3>| {
                let (mut off, mut all) = (0.0, 0.0);
                for (v, x) in grad.iter().zip(g.mesh.cell_centres()).take(g.n_cells() - 1) {
                    let slope = e[1] * at(*x, [e[0], e[1] - 1.0, 0.0]) / 3.0;
                    let right = [slope, 2.0 * slope, 2.0 * slope];
                    off += vec3::norm(vec3::sub(*v, right)).powi(2);
                    all += vec3::norm(right).powi(2);
                }
                (off / all).sqrt()
            };
            let (green, least) = (
                off(green_gauss(g, &values, &sides, 0)),
                off(least_squares(g, &values, &sides)),
            );
            println!("   {what}, {n}: error of the gradient, Green-Gauss {green:.3e}, least squares {least:.3e}");
        }
        for (row, holds) in [("M1", new >= 1.5), ("M1c", old <= 0.5), ("M2", ratio <= 0.2)] {
            if !holds {
                missed.push(format!("{row} {what}"));
            }
        }
    }
    assert!(missed.is_empty(), "{name}: {missed:?}");
}

#[test]
fn m1_k_epsilon() {
    order("k-epsilon");
}

#[test]
#[ignore = "known miss (ADR 1802 M1 and M2, amendment 3): omega: order -0.10 against 1.5, error 0.75 of that without the key against 0.2; k holds"]
fn m1_sst_known_miss() {
    order("SST");
}

#[test]
fn m1_wilcox() {
    order("Wilcox");
}

#[test]
#[ignore = "known miss (ADR 1802 M1 and M2, amendment 3): nuTilda: order -0.03 against 1.5, error 0.78 of that without the key against 0.2"]
fn m1_spalart_allmaras_known_miss() {
    order("Spalart-Allmaras");
}

#[test]
fn m3_bricks_have_no_such_part() {
    let g = cube(8, false);
    for name in MODELS {
        let [a, b] = [true, false].map(|always| settle(name, &g, always, 1.0, 1e-12).0);
        let pairs = a.iter().flatten().zip(b.iter().flatten());
        let off = pairs.fold(0.0, |s: f64, (a, b)| s.max((a / b - 1.0).abs()));
        println!("M3 {name}: {off:.2e}");
        assert!(off <= 1e-10, "M3 {name}: {off:.2e}");
    }
}

/// The cases of B3 among `cases` that reach the floor with the key.
fn floored(cases: &[(&str, f64)]) -> Vec<String> {
    let g = cube(6, true);
    let mut missed = Vec::new();
    for &(name, start) in cases {
        // without the key, not judged: does the model reach the floor by itself
        let [with, without] = [true, false].map(|always| settle(name, &g, always, start, 1e-9).1);
        println!("B3 {name} from {start:e}: cells on the floor over all iterations {with}, without the key {without}");
        if with > 0 {
            missed.push(format!("{name} from {start:e}: {with}"));
        }
    }
    missed
}

#[test]
fn b3_no_cell_reaches_the_floor() {
    let all = MODELS.into_iter().flat_map(|name| [(name, 1e-3), (name, 1e3)]);
    let cases: Vec<_> = all.filter(|c| *c != ("k-epsilon", 1e-3)).collect();
    let missed = floored(&cases);
    assert!(missed.is_empty(), "B3 {missed:?}");
}

#[test]
#[ignore = "known miss (ADR 1802 B3, amendment 6): 1020 hits of the floor on the way, 38 without the key, limit 0"]
fn b3_k_epsilon_from_a_small_start_known_miss() {
    let missed = floored(&[("k-epsilon", 1e-3)]);
    assert!(missed.is_empty(), "B3 {missed:?}");
}
