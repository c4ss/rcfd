//! F-1042 (ADR 1000): the Wedge6 and Wedge15 elements. Checks Q0 and W1 to W6 of the registration: the wedge rules against
//! the exact integrals of monomials, the sums and the Kronecker property of the shape functions, the derivatives against
//! central differences, the stiffness (symmetry, rank, rigid motions) on the reference and on distorted elements, the patch
//! test with all six strains and the cantilever against Timoshenko's tip deflection. Each test prints its numbers and `met`
//! or `MISSED` per row before one assertion.
//!
//! Distorted elements (registered): 5 per kind, the corners of the reference wedge scaled to edge 1 moved by vectors with
//! components uniform in [-0.15, 0.15] from xorshift64 seeded 1042, the Wedge15 mid-edge nodes at the moved edges'
//! midpoints plus components in [-0.05, 0.05]; a draw is kept only with det J > 0 at every quadrature point and node.

use rcfd_core::vec3::Vec3;
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::element::{element_for, Element};
use rcfd_fem::material::isotropic_elasticity;
use rcfd_fem::mesh::{ElementKind, FaceRef, SolidMesh};
use rcfd_fem::quadrature::{self, QuadratureRule};
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::wedge::upgrade_to_wedge15;
use rcfd_fem::{Constraint, Load, Material, SolidModel};

const SEED: u64 = 1042;
const KINDS: [ElementKind; 2] = [ElementKind::Wedge6, ElementKind::Wedge15];

/// xorshift64, a deterministic source only.
struct Rng(u64);

impl Rng {
    fn new() -> Rng {
        Rng(SEED)
    }
    fn uniform(&mut self) -> f64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        (x >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
    fn sym(&mut self, a: f64) -> f64 {
        a * (2.0 * self.uniform() - 1.0)
    }
}

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn equal(&mut self, name: &str, value: usize, want: usize) {
        let ok = value == want;
        println!("{name}: {value} (want {want}) {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name} = {value} != {want}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ------------------------------------------------------------------------------------------------------- elements and points

/// The reference wedge scaled to edge 1: `(xi, eta, (zeta + 1) / 2)` of each node.
fn scaled(kind: ElementKind) -> Vec<Vec3> {
    kind.reference_nodes()
        .iter()
        .map(|r| [r[0], r[1], 0.5 * (r[2] + 1.0)])
        .collect()
}

fn positive_everywhere(e: &dyn Element, kind: ElementKind, coords: &[Vec3]) -> bool {
    let rule = e.stiffness_rule();
    rule.points()
        .iter()
        .chain(kind.reference_nodes())
        .all(|&xi| e.point(coords, xi).is_ok_and(|p| p.det_j > 0.0))
}

/// The 5 distorted elements of a kind and the number of draws discarded.
fn distorted(kind: ElementKind, rng: &mut Rng) -> (Vec<Vec<Vec3>>, usize) {
    let e = element_for(kind);
    let base = scaled(ElementKind::Wedge6);
    let mut out = Vec::new();
    let mut discarded = 0;
    while out.len() < 5 {
        let corners: Vec<Vec3> = base
            .iter()
            .map(|p| [p[0] + rng.sym(0.15), p[1] + rng.sym(0.15), p[2] + rng.sym(0.15)])
            .collect();
        let mut coords = corners.clone();
        if kind == ElementKind::Wedge15 {
            for [a, b] in ElementKind::Wedge15.edges() {
                let (pa, pb) = (corners[*a], corners[*b]);
                coords.push([
                    0.5 * (pa[0] + pb[0]) + rng.sym(0.05),
                    0.5 * (pa[1] + pb[1]) + rng.sym(0.05),
                    0.5 * (pa[2] + pb[2]) + rng.sym(0.05),
                ]);
            }
        }
        if positive_everywhere(e, kind, &coords) {
            out.push(coords);
        } else {
            discarded += 1;
        }
    }
    (out, discarded)
}

/// The elements of both kinds (reference first, then the 5 distorted) and the 50 random points, drawn in that order from
/// one generator.
struct Sample {
    elements: Vec<(ElementKind, Vec<Vec<Vec3>>)>,
    random_points: Vec<[f64; 3]>,
}

fn sample() -> Sample {
    let mut rng = Rng::new();
    let mut elements = Vec::new();
    for kind in KINDS {
        let (d, discarded) = distorted(kind, &mut rng);
        println!(
            "{}: 5 distorted elements kept, {discarded} draws discarded",
            kind.name()
        );
        let mut all = vec![scaled(kind)];
        all.extend(d);
        elements.push((kind, all));
    }
    let random_points = (0..50)
        .map(|_| {
            let (mut u, mut v) = (rng.uniform(), rng.uniform());
            if u + v > 1.0 {
                (u, v) = (1.0 - u, 1.0 - v);
            }
            [u, v, 2.0 * rng.uniform() - 1.0]
        })
        .collect();
    Sample {
        elements,
        random_points,
    }
}

/// The evaluation points of a kind: its nodes, its stiffness rule's points and the 50 random points.
fn eval_points(kind: ElementKind, random: &[[f64; 3]]) -> Vec<[f64; 3]> {
    let mut v: Vec<[f64; 3]> = kind.reference_nodes().to_vec();
    v.extend_from_slice(element_for(kind).stiffness_rule().points());
    v.extend_from_slice(random);
    v
}

// ------------------------------------------------------------------------------------------------------------------- Q0

fn fact(n: u32) -> f64 {
    (1..=n).map(|k| k as f64).product()
}

fn q0_rule(checks: &mut Checks, rule: &QuadratureRule, n: u32) {
    let mut worst = 0.0f64;
    let mut count = 0;
    for a in 0..=(2 * n - 2) {
        for b in 0..=(2 * n - 2 - a) {
            for c in 0..=(2 * n - 1) {
                let tri = fact(a) * fact(b) / fact(a + b + 2);
                let line_abs = 2.0 / (c as f64 + 1.0);
                let exact = if c % 2 == 0 { tri * line_abs } else { 0.0 };
                let got: f64 = rule
                    .points()
                    .iter()
                    .zip(rule.weights())
                    .map(|(p, w)| w * p[0].powi(a as i32) * p[1].powi(b as i32) * p[2].powi(c as i32))
                    .sum();
                // Relative to the integral of the monomial's absolute value (equal to |exact| for even c).
                worst = worst.max((got - exact).abs() / (tri * line_abs));
                count += 1;
            }
        }
    }
    checks.at_most(
        &format!("Q0 {} ({count} monomials): max relative error", rule.name()),
        worst,
        1e-14,
    );
}

#[test]
fn q0_wedge_rules_integrate_their_degrees() {
    let mut checks = Checks::new();
    q0_rule(&mut checks, quadrature::wedge_2(), 2);
    q0_rule(&mut checks, quadrature::wedge_3(), 3);
    checks.finish();
}

// ------------------------------------------------------------------------------------------------------------- W1 to W3

#[test]
fn w1_sum_to_one_and_zero() {
    let s = sample();
    let mut checks = Checks::new();
    for (kind, elements) in &s.elements {
        let e = element_for(*kind);
        let points = eval_points(*kind, &s.random_points);
        let (mut sum_n, mut sum_g) = (0.0f64, 0.0f64);
        for coords in elements {
            for &xi in &points {
                let p = e.point(coords, xi).unwrap();
                sum_n = sum_n.max((p.n.iter().sum::<f64>() - 1.0).abs());
                for k in 0..3 {
                    sum_g = sum_g.max(p.grad.iter().map(|g| g[k]).sum::<f64>().abs());
                }
            }
        }
        checks.at_most(&format!("W1 {}: max |sum N_a - 1|", kind.name()), sum_n, 1e-14);
        checks.at_most(&format!("W1 {}: max |sum dN_a/dx_k|", kind.name()), sum_g, 1e-14);
    }
    checks.finish();
}

#[test]
fn w2_kronecker_at_the_nodes() {
    let mut checks = Checks::new();
    for kind in KINDS {
        let e = element_for(kind);
        let mut worst = 0.0f64;
        for (b, &xi) in kind.reference_nodes().iter().enumerate() {
            for (a, n) in e.shape_functions(xi).iter().enumerate() {
                let delta = if a == b { 1.0 } else { 0.0 };
                worst = worst.max((n - delta).abs());
            }
        }
        checks.at_most(&format!("W2 {}: max |N_a(x_b) - delta_ab|", kind.name()), worst, 1e-14);
    }
    checks.finish();
}

#[test]
fn w3_derivatives_against_central_differences() {
    let s = sample();
    let mut checks = Checks::new();
    let h = 1e-5;
    for kind in KINDS {
        let e = element_for(kind);
        let mut worst = 0.0f64;
        for xi in eval_points(kind, &s.random_points) {
            let d = e.shape_derivatives(xi);
            for k in 0..3 {
                let (mut p, mut m) = (xi, xi);
                p[k] += h;
                m[k] -= h;
                let (np, nm) = (e.shape_functions(p), e.shape_functions(m));
                for a in 0..d.len() {
                    worst = worst.max((d[a][k] - (np[a] - nm[a]) / (2.0 * h)).abs());
                }
            }
        }
        checks.at_most(
            &format!("W3 {}: max |dN/dxi - central difference|", kind.name()),
            worst,
            1e-7,
        );
    }
    checks.finish();
}

// ------------------------------------------------------------------------------------------------------------------- W4

/// Eigenvalues of a symmetric matrix (row-major, size n) by the cyclic Jacobi method.
fn jacobi_eigenvalues(mut a: Vec<f64>, n: usize) -> Vec<f64> {
    for _sweep in 0..100 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j)))
            .map(|(i, j)| a[i * n + j] * a[i * n + j])
            .sum();
        let diag: f64 = (0..n).map(|i| a[i * n + i] * a[i * n + i]).sum();
        if off <= 1e-30 * diag {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..n {
                    let (akp, akq) = (a[k * n + p], a[k * n + q]);
                    a[k * n + p] = c * akp - s * akq;
                    a[k * n + q] = s * akp + c * akq;
                }
                for k in 0..n {
                    let (apk, aqk) = (a[p * n + k], a[q * n + k]);
                    a[p * n + k] = c * apk - s * aqk;
                    a[q * n + k] = s * apk + c * aqk;
                }
            }
        }
    }
    (0..n).map(|i| a[i * n + i]).collect()
}

/// The six rigid motions of the nodes: three translations, three rotations about the centroid.
fn rigid_motions(coords: &[Vec3]) -> Vec<Vec<f64>> {
    let n = coords.len() as f64;
    let c: Vec3 = std::array::from_fn(|i| coords.iter().map(|p| p[i]).sum::<f64>() / n);
    let mut out = Vec::new();
    for k in 0..3 {
        out.push(
            coords
                .iter()
                .flat_map(|_| std::array::from_fn::<f64, 3, _>(|i| f64::from(i == k)))
                .collect(),
        );
    }
    for k in 0..3 {
        let mut axis = [0.0; 3];
        axis[k] = 1.0;
        out.push(
            coords
                .iter()
                .flat_map(|p| {
                    let d = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
                    [
                        axis[1] * d[2] - axis[2] * d[1],
                        axis[2] * d[0] - axis[0] * d[2],
                        axis[0] * d[1] - axis[1] * d[0],
                    ]
                })
                .collect(),
        );
    }
    out
}

#[test]
fn w4_stiffness_symmetry_rank_rigid_motions() {
    let s = sample();
    let mut checks = Checks::new();
    let d = isotropic_elasticity(2e11, 0.3);
    for (kind, elements) in &s.elements {
        let want_rank = if *kind == ElementKind::Wedge6 { 12 } else { 39 };
        let e = element_for(*kind);
        for (i, coords) in elements.iter().enumerate() {
            let tag = if i == 0 {
                format!("{} reference", kind.name())
            } else {
                format!("{} distorted {i}", kind.name())
            };
            let k = e.stiffness(coords, &d).unwrap();
            let n = k.size();
            let kmax = k.values().iter().fold(0.0f64, |m, v| m.max(v.abs()));
            let mut asym = 0.0f64;
            for r in 0..n {
                for c in 0..n {
                    asym = asym.max((k.get(r, c) - k.get(c, r)).abs());
                }
            }
            checks.at_most(&format!("W4 {tag}: max |K - K^T| / max |K|"), asym / kmax, 1e-13);
            let ev = jacobi_eigenvalues(k.values().to_vec(), n);
            let lmax = ev.iter().fold(0.0f64, |m, v| m.max(*v));
            let rank = ev.iter().filter(|&&l| l > 1e-10 * lmax).count();
            checks.equal(&format!("W4 {tag}: rank (eigenvalues > 1e-10 max)"), rank, want_rank);
            let mut force = 0.0f64;
            for r in rigid_motions(coords) {
                let rmax = r.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                let f = k.matvec(&r);
                let fmax = f.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                force = force.max(fmax / (kmax * rmax));
            }
            checks.at_most(
                &format!("W4 {tag}: max |K r| / (max |K| max |r|), 6 rigid motions"),
                force,
                1e-11,
            );
        }
    }
    checks.finish();
}

// ------------------------------------------------------------------------------------------------------------- meshes

/// A box `[0, size]` of `n` cells per direction, each square of the `(x, y)` grid split into 2 triangles by its diagonal
/// from its lowest corner and swept through `z`: a Wedge6 mesh, nodes numbered with `x` fastest.
fn prism_box(n: [usize; 3], size: [f64; 3]) -> SolidMesh {
    let tag = |i: usize, j: usize, k: usize| i + (n[0] + 1) * (j + (n[1] + 1) * k);
    let mut nodes = Vec::new();
    for k in 0..=n[2] {
        for j in 0..=n[1] {
            for i in 0..=n[0] {
                nodes.push([
                    size[0] * i as f64 / n[0] as f64,
                    size[1] * j as f64 / n[1] as f64,
                    size[2] * k as f64 / n[2] as f64,
                ]);
            }
        }
    }
    let mut conn = Vec::new();
    for k in 0..n[2] {
        for j in 0..n[1] {
            for i in 0..n[0] {
                for tri in [
                    [(i, j), (i + 1, j), (i + 1, j + 1)],
                    [(i, j), (i + 1, j + 1), (i, j + 1)],
                ] {
                    conn.extend(tri.iter().map(|&(a, b)| tag(a, b, k)));
                    conn.extend(tri.iter().map(|&(a, b)| tag(a, b, k + 1)));
                }
            }
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Wedge6, conn).unwrap();
    let ne = mesh.n_elements();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh
}

/// The mesh with node `i` at `nodes[i]`, blocks and sets copied.
fn with_nodes(mesh: &SolidMesh, nodes: Vec<Vec3>) -> SolidMesh {
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    out
}

fn model_of(mesh: SolidMesh, e: f64, nu: f64) -> SolidModel {
    let mut model = SolidModel::new(mesh);
    model
        .add_material("all", Material::isotropic_elastic(e, nu, 0.0, 0.0).unwrap())
        .unwrap();
    model
}

// ------------------------------------------------------------------------------------------------------------------- W5

const PATCH_A: [[f64; 3]; 3] = [[1e-3, 2e-3, 3e-3], [4e-3, 5e-3, 6e-3], [7e-3, 8e-3, 10e-3]];
const PATCH_C: Vec3 = [1e-3, -2e-3, 3e-3];

fn patch_u(x: Vec3) -> Vec3 {
    std::array::from_fn(|i| PATCH_C[i] + (0..3).map(|m| PATCH_A[i][m] * x[m]).sum::<f64>())
}

#[test]
fn w5_patch_test_six_strains() {
    let mut checks = Checks::new();
    let a = PATCH_A;
    let eps_a = [
        a[0][0],
        a[1][1],
        a[2][2],
        a[0][1] + a[1][0],
        a[1][2] + a[2][1],
        a[2][0] + a[0][2],
    ];
    let eps_max = eps_a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let base = prism_box([2, 2, 2], [1.0, 1.0, 1.0]);
    let mut rng = Rng::new();
    let mut nodes = base.nodes().to_vec();
    let on_boundary = |p: &Vec3| p.iter().any(|&c| c == 0.0 || c == 1.0);
    let mut moved = 0;
    for p in nodes.iter_mut() {
        if !on_boundary(p) {
            for c in p.iter_mut() {
                *c += rng.sym(0.1);
            }
            moved += 1;
        }
    }
    println!("W5: {moved} interior nodes moved");
    let wedge6 = with_nodes(&base, nodes);
    for kind in KINDS {
        let mesh = if kind == ElementKind::Wedge6 {
            wedge6.clone()
        } else {
            upgrade_to_wedge15(&wedge6).unwrap().0
        };
        assert_eq!(mesh.n_elements(), 16);
        let model = model_of(mesh, 1.0, 0.3);
        let mesh = model.mesh();
        let mut prescribed = Vec::new();
        for (node, p) in mesh.nodes().iter().enumerate() {
            if on_boundary(p) {
                for (k, v) in patch_u(*p).iter().enumerate() {
                    prescribed.push(Prescribed::new(node, k, *v));
                }
            }
        }
        let result = solve_static_with(&model, &prescribed, &[], &StaticOptions::default()).unwrap();
        let e = element_for(kind);
        let mut worst = 0.0f64;
        for el in 0..mesh.n_elements() {
            let conn = mesh.element_nodes(el);
            let coords: Vec<Vec3> = conn.iter().map(|&n| mesh.nodes()[n]).collect();
            let u: Vec<f64> = conn.iter().flat_map(|&n| result.displacement(n).to_vec()).collect();
            for &xi in e.stiffness_rule().points() {
                let eps = e.strain_at(&coords, &u, xi).unwrap();
                for r in 0..6 {
                    worst = worst.max((eps[r] - eps_a[r]).abs() / eps_max);
                }
            }
        }
        checks.at_most(
            &format!(
                "W5 {}: max |eps - eps_A| / max |eps_A| at every quadrature point",
                kind.name()
            ),
            worst,
            1e-10,
        );
    }
    checks.finish();
}

// ------------------------------------------------------------------------------------------------------------------- W6

#[test]
fn w6_cantilever_against_beam_theory() {
    let mut checks = Checks::new();
    let (l, b, h, e_mod, p) = (10.0, 1.0, 1.0, 1.0, 1e-3);
    let g = e_mod / 2.0;
    let i = b * h * h * h / 12.0;
    let kappa = 5.0 / 6.0;
    let beam = p * l * l * l / (3.0 * e_mod * i) + p * l / (kappa * g * b * h);
    println!("W6: Timoshenko tip deflection {beam:.6}");
    for (kind, n, limit) in [
        (ElementKind::Wedge15, [20, 1, 2], 2e-2),
        (ElementKind::Wedge6, [80, 2, 4], 5e-2),
    ] {
        let mut mesh = prism_box(n, [l, b, h]);
        let root: Vec<usize> = (0..mesh.nodes().len()).filter(|&v| mesh.nodes()[v][0] == 0.0).collect();
        mesh.add_node_set("root", root).unwrap();
        let tip: Vec<FaceRef> = mesh
            .face_incidence()
            .into_iter()
            .filter(|(key, m)| m.len() == 1 && key.iter().all(|&v| mesh.nodes()[v][0] == l))
            .map(|(_, m)| m[0])
            .collect();
        mesh.add_surface_set("tip", tip).unwrap();
        let mesh = if kind == ElementKind::Wedge15 {
            upgrade_to_wedge15(&mesh).unwrap().0
        } else {
            mesh
        };
        let mut model = model_of(mesh, e_mod, 0.0);
        for k in 0..3 {
            model.add_constraint(Constraint::displacement("root", k, 0.0)).unwrap();
        }
        model.add_load(Load::traction("tip", [0.0, 0.0, p / (b * h)])).unwrap();
        let result = solve_static(&model, &StaticOptions::default()).unwrap();
        let tip_nodes = model.mesh().surface_set_nodes("tip").unwrap();
        let uz = tip_nodes.iter().map(|&v| result.displacement(v)[2]).sum::<f64>() / tip_nodes.len() as f64;
        println!(
            "W6 {}: {} elements, {} tip nodes, mean tip u_z {uz:.6}",
            kind.name(),
            model.mesh().n_elements(),
            tip_nodes.len()
        );
        checks.at_most(
            &format!("W6 {}: |u_z - beam| / beam", kind.name()),
            (uz - beam).abs() / beam,
            limit,
        );
    }
    checks.finish();
}
