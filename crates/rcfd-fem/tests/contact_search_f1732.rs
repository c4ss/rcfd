//! F-1732 (ADR 1788), T4: a contact finds the same faces, gaps and tangents with the grid, which leaves out faces that cannot
//! win, as with the loop over all of them; the tangent is the derivative of the force; and the places that the estimate of a
//! contact counts are those of the tangent with every point closed.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::contact::fields::closed_entries;
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactSet, QuadraticContactor, SearchMethod, Target};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::nonlinear::Contribution;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{SolidMesh, SolidModel};
use std::collections::BTreeSet;

const PENALTY: f64 = 1e9;

fn block(kind: &str, cells: usize, map: impl Fn(Vec3) -> Vec3) -> SolidMesh {
    let (size, n) = ([1.0, 1.0, 0.3], [cells, cells, 1]);
    let mesh = match kind {
        "tet4" => tet_box([0.0; 3], size, n).unwrap(),
        "tet10" => upgrade_to_tet10(&tet_box([0.0; 3], size, n).unwrap()).unwrap().0,
        "hex8" => hex_box([0.0; 3], size, n).unwrap(),
        _ => upgrade_to_hex20(&hex_box([0.0; 3], size, n).unwrap()).unwrap().0,
    };
    mesh.with_nodes(mesh.nodes().iter().map(|&x| map(x)).collect()).unwrap()
}

/// Two blocks whose joint is curved, the upper one shifted, a little tilted and partly inside the lower one.
fn model(kind: &str) -> SolidModel {
    let wave = |x: Vec3| 0.03 * (x[0] - 0.4).powi(2) - 0.02 * x[0] * x[1];
    let low = block(kind, 4, |x| [x[0], x[1], x[2] - 0.3 + wave(x)]);
    let up = block(kind, 3, |x| {
        let y = [x[0] + 0.11, x[1] - 0.07, x[2]];
        [y[0], y[1], y[2] + wave(y) + 0.004 * (y[0] - 0.5)]
    });
    SolidModel::new(assemble_parts(&[("low", &low), ("up", &up)]).unwrap())
}

fn pair() -> ContactPair {
    ContactPair::new("low.zmax", Target::Surface("up.zmin".into()), PENALTY)
}

/// A displacement that turns and bends both blocks.
fn moved(model: &SolidModel) -> Vec<f64> {
    let dofs = model.dof_map();
    let mut u = vec![0.0; dofs.n_equations()];
    for (n, x) in model.mesh().nodes().iter().enumerate() {
        let e = dofs.equation(n, 0).unwrap();
        u[e] = 1e-3 * x[1];
        u[e + 1] = -2e-3 * x[2];
        u[e + 2] = 2e-3 * (x[0] * x[0] - x[1]) * if x[2] > 0.0 { -1.0 } else { 1.0 };
    }
    u
}

fn all_options() -> Vec<(&'static str, ContactOptions)> {
    let o = ContactOptions::new(1, 1e-9);
    let mortar = o.clone().quadratic_contactor(QuadraticContactor::Mortar);
    vec![
        ("points", o),
        ("mortar", mortar.clone()),
        ("small sliding", mortar.small_sliding(true)),
    ]
}

type Triplets = Vec<(usize, usize, f64)>;

fn force_and_tangent(set: &ContactSet, u: &[f64]) -> (Vec<f64>, Triplets) {
    let (mut f, mut t) = (vec![0.0; u.len()], Vec::new());
    set.add(u, 1.0, &mut f, &mut t).unwrap();
    (f, t)
}

#[test]
fn t4_the_grid_and_all_faces() {
    for kind in ["tet4", "tet10", "hex8", "hex20"] {
        let m = model(kind);
        let u = moved(&m);
        for (name, o) in all_options() {
            for state in [vec![0.0; u.len()], u.clone()] {
                let [grid, all] = [SearchMethod::Buckets, SearchMethod::AllFaces]
                    .map(|s| ContactSet::new(&m, &[pair()], &o.clone().search_method(s)).unwrap());
                let [a, b] = [&grid, &all].map(|s| s.evaluate(&state).unwrap());
                let count = |f: &dyn Fn(&rcfd_fem::contact::ContactNode) -> bool| a.iter().filter(|n| f(n)).count();
                let (closed, lost) = (count(&|n| n.active), count(&|n| n.gap.is_none()));
                println!(
                    "T4 {kind} {name}: {} entries, {closed} closed, {lost} without a face",
                    a.len()
                );
                assert!(closed > 0 && lost > 0 && closed + lost < a.len());
                assert_eq!(format!("{a:?}"), format!("{b:?}"), "{kind} {name}");
                let bits = |(f, t): (Vec<f64>, Triplets)| {
                    let f: Vec<u64> = f.into_iter().map(f64::to_bits).collect();
                    let t: Vec<_> = t.into_iter().map(|(r, c, v)| (r, c, v.to_bits())).collect();
                    (f, t)
                };
                let [a, b] = [&grid, &all].map(|s| bits(force_and_tangent(s, &state)));
                assert!(a == b, "{kind} {name}: the force or the tangent");
            }
        }
    }
}

#[test]
fn t4_the_tangent_is_the_derivative() {
    for kind in ["tet4", "tet10", "hex8", "hex20"] {
        let m = model(kind);
        // off the places where two faces are equally near: the force has a step there (ADR 1788 amendment 3)
        let mut u = moved(&m);
        for (k, u) in u.iter_mut().enumerate() {
            *u += 1e-4 * (((13 * k + 5) % 17) as f64 / 17.0 - 0.5);
        }
        for (name, o) in all_options() {
            let set = ContactSet::new(&m, &[pair()], &o).unwrap();
            // a direction without a pattern
            let v: Vec<f64> = (0..u.len()).map(|k| ((7 * k + 3) % 11) as f64 / 11.0 - 0.5).collect();
            let h = 1e-7;
            let at = |s: f64| {
                let w: Vec<f64> = u.iter().zip(&v).map(|(a, b)| a + s * h * b).collect();
                let set = ContactSet::new(&m, &[pair()], &o).unwrap();
                let places: Vec<_> = set.evaluate(&w).unwrap().iter().map(|n| (n.active, n.face)).collect();
                (force_and_tangent(&set, &w).0, places)
            };
            let ((plus, a), (minus, b)) = (at(1.0), at(-1.0));
            assert!(
                a == b,
                "{kind} {name}: a point opens, closes or changes its face within the step"
            );
            let mut kv = vec![0.0; u.len()];
            for (r, c, k) in force_and_tangent(&set, &u).1 {
                kv[r] += k * v[c];
            }
            let size = kv.iter().fold(0.0f64, |a, x| a.max(x.abs()));
            let off = (0..u.len()).map(|i| ((plus[i] - minus[i]) / (2.0 * h) - kv[i]).abs());
            let off = off.fold(0.0, f64::max) / size;
            println!("T4 {kind} {name}: the tangent is {off:.2e} off");
            assert!(off <= 1e-6, "{kind} {name}: {off:e}");
        }
    }
}

#[test]
fn t4_the_places_of_a_closed_contact() {
    for kind in ["tet4", "tet10", "hex8", "hex20"] {
        let m = model(kind);
        for (name, o) in all_options() {
            let entries = closed_entries(&m, &[pair()], &o).unwrap();
            let places: BTreeSet<_> = entries.iter().map(|&(r, c, _)| (r, c)).collect();
            assert_eq!(places.len(), entries.len(), "{kind} {name}: each place once");
            // the overlap that closes every point, as the estimate takes it
            let nodes = m.mesh().nodes();
            let size = |c: usize| {
                let of = nodes.iter().map(|x| x[c]);
                of.clone().fold(f64::MIN, f64::max) - of.fold(f64::MAX, f64::min)
            };
            let overlap = 2.0 * (0..3).map(size).sum::<f64>();
            let set = ContactSet::new(&m, &[pair().offset(-overlap)], &o).unwrap();
            let mut t = Vec::new();
            let zero = vec![0.0; m.dof_map().n_equations()];
            set.add_fallback_tangent(&zero, 1.0, &mut t).unwrap();
            let want: BTreeSet<_> = t.iter().map(|&(r, c, _)| (r, c)).collect();
            println!("T4 {kind} {name}: {} places in {} entries", want.len(), t.len());
            assert!(places == want, "{kind} {name}");
        }
    }
}
