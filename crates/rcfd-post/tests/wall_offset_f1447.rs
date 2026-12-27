//! F-1447 (ADR 1583): the wall shear of skewed wall cells. T1, T2 and N1 (a linear velocity has the exact traction), O1 and O2 (the
//! term of the momentum equation), V1 (a rigid rotation added to a flow changes no traction). Every value is printed.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::diffusion::{laplacian, laplacian_masked};
use rcfd_fv::gradient::least_squares;
use rcfd_fv::sixdof::{patch_face_forces, patch_face_forces_offset, patch_force_moment_offset, WallLoad, WallStress};
use rcfd_fv::wall_offset::{add_to_rhs, offset_over_distance};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, warp, Grading};
use rcfd_post::derived::{wall_shear, wall_shear_offset};
use rcfd_post::integrals::{wall_force_and_moment_offset, wall_force_and_moment_second_order_offset, PatchForce};
use std::sync::Arc;

const RHO: f64 = 1.3;
const NU: f64 = 0.7;
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];
const ORIGIN: Vec3 = [0.2, -0.1, 0.3];
/// `d u_i / d x_j`: every entry differs, and it is not symmetric.
const G: [[f64; 3]; 3] = [[0.3, -1.1, 0.7], [0.9, 0.4, -0.5], [-0.8, 1.3, -0.6]];

/// W: one row of 8 cells between the walls `y = -h` and `y = h`, `h = 0.1 + 0.1 x`.
fn wedge() -> FvGeometry {
    let flat = box_mesh([8, 1, 1], [1.0, 2.0, 0.25], [Grading::Uniform; 3]).unwrap();
    let mesh = warp(&flat, |p| [p[0], (p[1] - 1.0) * (0.1 + 0.1 * p[0]), p[2]]).unwrap();
    FvGeometry::new(Arc::new(mesh)).unwrap()
}

/// X: a box in which every wall cell is skewed in both directions, no two alike.
fn warped() -> FvGeometry {
    let flat = box_mesh([6, 5, 4], [1.0; 3], [Grading::Uniform; 3]).unwrap();
    let mesh = warp(&flat, |p| {
        let [x, y, z] = p;
        [
            x + 0.05 * (3.0 * y + 2.0 * z).sin(),
            y + 0.05 * (4.0 * z + 1.5 * x).sin(),
            z + 0.05 * (3.5 * x + 2.5 * y).sin(),
        ]
    })
    .unwrap();
    FvGeometry::new(Arc::new(mesh)).unwrap()
}

/// The velocity `of(x)` in every cell and on every boundary face, there as a fixed value.
fn field(g: &FvGeometry, of: impl Fn(Vec3) -> Vec3) -> VectorField {
    let mut u = VectorField::from_fn("u", g, &of);
    for p in g.mesh.patches() {
        let values = p.faces().map(|f| of(g.mesh.face_centres()[f])).collect();
        u.set_bc(g, &p.name, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    u
}

fn times(m: &[[f64; 3]; 3], v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| vec3::dot(m[i], v))
}

fn transposed(m: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i]))
}

fn linear(x: Vec3) -> Vec3 {
    vec3::add([0.4, -0.2, 0.9], times(&G, x))
}

/// `-rho nu (G + G^T) . S` on every face of `patch`.
fn exact(g: &FvGeometry, patch: &str, m: &[[f64; 3]; 3]) -> Vec<Vec3> {
    let force = |f: usize| {
        let s = g.mesh.face_area_vectors()[f];
        vec3::scale(vec3::add(times(m, s), times(&transposed(m), s)), -RHO * NU)
    };
    g.mesh.patch(patch).unwrap().faces().map(force).collect()
}

/// The largest difference over the largest `b`.
fn apart(a: &[Vec3], b: &[Vec3]) -> f64 {
    assert_eq!(a.len(), b.len());
    let largest = |v: &mut dyn Iterator<Item = Vec3>| v.map(vec3::norm).fold(0.0, f64::max);
    largest(&mut a.iter().zip(b).map(|(x, y)| vec3::sub(*x, *y))) / largest(&mut b.iter().copied())
}

fn resultant(g: &FvGeometry, patch: &str, forces: &[Vec3]) -> [Vec3; 2] {
    let faces = g.mesh.patch(patch).unwrap().faces();
    faces.zip(forces).fold([vec3::ZERO; 2], |[f, m], (i, d)| {
        let arm = vec3::sub(g.mesh.face_centres()[i], ORIGIN);
        [vec3::add(f, *d), vec3::add(m, vec3::cross(arm, *d))]
    })
}

fn check(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (limit {limit:e})");
    assert!(value <= limit, "{what}: {value:e} > {limit:e}");
}

#[test]
fn t1_a_linear_velocity_has_the_exact_traction() {
    for (name, g, walls) in [("W", wedge(), &SIDES[2..4]), ("X", warped(), &SIDES[..])] {
        let u = field(&g, linear);
        let p = ScalarField::uniform("p", &g, 0.0);
        let zero = vec![0.0; g.mesh.n_boundary_faces()];
        for &wall in walls {
            let want = exact(&g, wall, &G);
            let patch = [wall.to_string()];
            let loads = patch_face_forces_offset(&g, &u, &p, RHO, NU, &patch, None, None).unwrap();
            check(&format!("T1 {name} {wall}, loads"), apart(&loads, &want), 1e-10);

            let without = patch_face_forces(&g, &u, &p, RHO, NU, &patch, None).unwrap();
            let n1 = apart(&without, &want);
            println!("N1 {name} {wall}: {n1:.3e}");
            assert!(n1 >= 1e-2, "N1 {name} {wall}: {n1:e}");

            let total = resultant(&g, wall, &want);
            let load = WallLoad {
                rho: RHO,
                nu: NU,
                nu_face: None,
                wall_dpdn: None,
                wall_stress: WallStress::OwnerCell,
            };
            let (f, m) = patch_force_moment_offset(&g, &u, &p, &load, &patch, ORIGIN, true).unwrap();
            check(&format!("T1 {name} {wall}, body load"), apart(&[f, m], &total), 1e-10);

            let report = |(f, m): (PatchForce, Vec3)| [f.total(), m];
            let nu_face = vec![NU; g.mesh.n_faces()];
            for nu_face in [None, Some(nu_face.as_slice())] {
                let r = wall_force_and_moment_offset(&g, wall, &u, &zero, NU, nu_face, RHO, ORIGIN, false).unwrap();
                check(&format!("T1 {name} {wall}, report"), apart(&report(r), &total), 1e-10);
            }
            if name == "X" {
                // W has one cell between its walls, no second one for the quadratic
                let r =
                    wall_force_and_moment_second_order_offset(&g, wall, &u, &p.values, NU, RHO, ORIGIN, false).unwrap();
                check(
                    &format!("T1 {name} {wall}, second order"),
                    apart(&report(r), &total),
                    1e-10,
                );
            }

            let ub = u.boundary_values(&g);
            let shear = wall_shear(&g, wall, &u.values, &ub, RHO, NU).unwrap();
            let add = wall_shear_offset(&g, wall, &u, RHO, NU).unwrap();
            let shear: Vec<Vec3> = shear.iter().zip(&add).map(|(a, b)| vec3::add(*a, *b)).collect();
            let want: Vec<Vec3> = g
                .mesh
                .patch(wall)
                .unwrap()
                .faces()
                .map(|f| {
                    let n = g.normal(f);
                    let s = times(&G, n);
                    vec3::scale(vec3::sub(s, vec3::scale(n, vec3::dot(s, n))), -RHO * NU)
                })
                .collect();
            check(&format!("T1 {name} {wall}, wall_shear"), apart(&shear, &want), 1e-10);
        }
    }
}

#[test]
fn t2_with_the_walls_own_velocity() {
    let g = wedge();
    // `wall_tilt` has no component along z, where this mesh is one cell deep; the points of the wall have
    let (about_z, oblique) = ([0.0, 0.0, 1.9], [0.4, -0.7, 1.9]);
    for wall in ["ymin", "ymax"] {
        let first = g.mesh.patch(wall).unwrap().faces().start;
        let (n, x0) = (g.normal(first), g.mesh.face_centres()[first]);
        let along = vec3::unit([n[1], -n[0], 0.6]);
        let velocity = |spin: Vec3, x: Vec3| {
            let shear = vec3::scale(along, 2.3 * vec3::dot(vec3::sub(x, x0), n));
            vec3::add(vec3::cross(spin, x), shear)
        };
        // the rotation has no strain rate
        let shear = [0, 1, 2].map(|i| [0, 1, 2].map(|j| 2.3 * along[i] * n[j]));
        let want = exact(&g, wall, &shear);
        let u = field(&g, |x| velocity(oblique, x));
        let p = ScalarField::uniform("p", &g, 0.0);
        let patch = [wall.to_string()];
        let points: Vec<Vec3> = g.mesh.points().iter().map(|x| velocity(oblique, *x)).collect();
        let loads = patch_face_forces_offset(&g, &u, &p, RHO, NU, &patch, None, Some(&points)).unwrap();
        check(&format!("T2 {wall}, points"), apart(&loads, &want), 1e-10);

        let u = field(&g, |x| velocity(about_z, x));
        let total = resultant(&g, wall, &want);
        let load = WallLoad {
            rho: RHO,
            nu: NU,
            nu_face: None,
            wall_dpdn: None,
            wall_stress: WallStress::WallVelocity,
        };
        let (f, m) = patch_force_moment_offset(&g, &u, &p, &load, &patch, ORIGIN, true).unwrap();
        check(&format!("T2 {wall}, body load"), apart(&[f, m], &total), 1e-10);
        let zero = vec![0.0; g.mesh.n_boundary_faces()];
        let (f, m) = wall_force_and_moment_offset(&g, wall, &u, &zero, NU, None, RHO, ORIGIN, true).unwrap();
        check(&format!("T2 {wall}, report"), apart(&[f.total(), m], &total), 1e-10);
    }
}

#[test]
fn o1_the_operator_without_a_gradient_and_the_term_hold_a_linear_velocity() {
    let g = wedge();
    let u = field(&g, linear);
    let gamma = vec![NU; g.mesh.n_faces()];
    let ub = u.boundary_values(&g);
    for k in 0..3 {
        let bc = u.boundary_coeffs(&g, k);
        let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
        let bvals: Vec<f64> = ub.iter().map(|v| v[k]).collect();
        let largest = (g.n_internal..g.mesh.n_faces())
            .map(|f| (NU * vec3::dot(G[k], g.mesh.face_area_vectors()[f])).abs())
            .fold(0.0, f64::max);
        let worst = |r: Vec<f64>| r.iter().fold(0.0f64, |a, x| a.max(x.abs())) / largest;
        let mut m = laplacian(&g, &gamma, &bc, None);
        let without = worst(m.residual(&cells));
        add_to_rhs(&g, &gamma, &bc, &cells, &bvals, &mut m.b);
        println!("O1 component {k}, without the term: {without:.3e}");
        assert!(without >= 1e-2);
        check(&format!("O1 component {k}"), worst(m.residual(&cells)), 1e-10);
    }
}

#[test]
fn o2_the_term_is_the_one_of_the_operator_with_a_gradient() {
    let g = warped();
    let u = noise(&g, 0.0);
    let gamma: Vec<f64> = (0..g.mesh.n_faces()).map(|f| 0.5 + (f % 7) as f64).collect();
    let walls_only: Vec<bool> = (0..g.mesh.n_faces()).map(|f| f < g.n_internal).collect();
    let ub = u.boundary_values(&g);
    for k in 0..3 {
        let bc = u.boundary_coeffs(&g, k);
        let cells: Vec<f64> = u.values.iter().map(|v| v[k]).collect();
        let bvals: Vec<f64> = ub.iter().map(|v| v[k]).collect();
        let grad = least_squares(&g, &cells, &bvals);
        let with = laplacian_masked(&g, &gamma, &bc, Some(&grad), &walls_only);
        let mut m = laplacian(&g, &gamma, &bc, None);
        let before = m.b.clone();
        add_to_rhs(&g, &gamma, &bc, &cells, &bvals, &mut m.b);
        let size = |a: &[f64], b: &[f64]| a.iter().zip(b).fold(0.0f64, |s, (x, y)| s.max((x - y).abs()));
        assert!(size(&with.b, &before) > 0.0);
        let largest = with.b.iter().fold(0.0f64, |a, x| a.max(x.abs()));
        check(&format!("O2 component {k}"), size(&m.b, &with.b) / largest, 1e-12);
    }
}

/// Values without any order in the cells and on the faces, plus the rotation of speed `spin` about an oblique axis.
fn noise(g: &FvGeometry, spin: f64) -> VectorField {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
    };
    let rotation = |x: Vec3| vec3::scale(vec3::cross([0.6, 0.0, 0.8], x), spin);
    let mut u = VectorField::uniform("u", g, vec3::ZERO);
    for (v, x) in u.values.iter_mut().zip(g.mesh.cell_centres()) {
        *v = vec3::add([next(), next(), next()], rotation(*x));
    }
    for p in g.mesh.patches() {
        let at = |f: usize| rotation(g.mesh.face_centres()[f]);
        let values = p.faces().map(|f| vec3::add([next(), next(), next()], at(f))).collect();
        u.set_bc(g, &p.name, Box::new(FixedValue(Profile::PerFace(values))))
            .unwrap();
    }
    u
}

#[test]
fn v1_a_rotation_of_the_whole_flow_changes_no_traction() {
    let g = warped();
    let steepest = (g.n_internal..g.mesh.n_faces())
        .map(|f| vec3::norm(offset_over_distance(&g, f)))
        .fold(0.0, f64::max);
    println!("X: largest e/dn {steepest:.3}");
    let p = ScalarField::uniform("p", &g, 0.0);
    let patches = SIDES.map(String::from);
    let (rest, turning) = (noise(&g, 0.0), noise(&g, 100.0));
    let with = |u: &VectorField| patch_face_forces_offset(&g, u, &p, RHO, NU, &patches, None, None).unwrap();
    check("V1", apart(&with(&turning), &with(&rest)), 1e-10);
    let without = |u: &VectorField| patch_face_forces(&g, u, &p, RHO, NU, &patches, None).unwrap();
    println!(
        "V1 without the option: {:.3e}",
        apart(&without(&turning), &without(&rest))
    );
}
