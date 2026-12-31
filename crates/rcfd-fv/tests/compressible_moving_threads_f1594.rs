//! F-1594 (ADR 1679), rows B1 to B5: the compressible step with and without mesh motion has the bits of one thread on 2 and 4
//! threads, a moved mesh is the mesh built anew from the moved points, and the smoothing that keeps its data gives the points
//! of the smoothing that does not.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use bench::{pose, run, solver, technique, tet_box};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::smoothing::{smooth_displacement, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::vecops::SERIAL_LEN;
use rcfd_mesh::gen::{annulus_3d_sector, Grading};
use rcfd_mesh::motion::{moved_mesh, patch_points};
use rcfd_mesh::Mesh;
use std::sync::Arc;

fn on_threads<R: Send>(n: usize, f: impl FnOnce() -> R + Send) -> R {
    rayon::ThreadPoolBuilder::new()
        .num_threads(n)
        .build()
        .unwrap()
        .install(f)
}

/// The number of values with other bits.
fn differ<'a>(a: impl IntoIterator<Item = &'a f64>, b: impl IntoIterator<Item = &'a f64>) -> usize {
    let (a, b): (Vec<_>, Vec<_>) = (a.into_iter().collect(), b.into_iter().collect());
    assert_eq!(a.len(), b.len());
    a.iter().zip(&b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

/// The state, the mesh speeds and the next stable step.
fn numbers(s: &CompressibleSolver) -> Vec<f64> {
    let mut out: Vec<f64> = s.u.iter().flatten().copied().collect();
    out.extend(s.mesh_speeds().unwrap_or_default());
    out.extend([s.time, s.max_dt(), s.max_dt_ale()]);
    assert!(out.iter().all(|x| x.is_finite()));
    out
}

fn same_on_all_threads(what: &str, f: impl Fn() -> Vec<f64> + Sync) {
    let one = on_threads(1, &f);
    for t in [2, 4] {
        let many = on_threads(t, &f);
        assert_eq!(differ(&many, &one), 0, "{what}, {t} threads: values with other bits");
    }
}

/// More cells than the loops need to go to the pool.
fn large() -> Mesh {
    let mesh = tet_box(18);
    assert!(mesh.n_cells() > SERIAL_LEN, "too few cells for the threads");
    mesh
}

#[test]
fn b1_the_moving_step_has_the_bits_of_one_thread() {
    let mesh = large();
    let tech = technique(&mesh, SmoothingMethod::Laplacian);
    same_on_all_threads("moving", || {
        let mut s = solver(tech.geom0.clone(), CompSettings::default());
        run(&mut s, &tech, 3);
        assert!(s.mesh_speeds().unwrap().iter().any(|w| *w != 0.0), "nothing moves");
        numbers(&s)
    });
}

#[test]
fn b2_the_step_without_motion_has_the_bits_of_one_thread() {
    let geom = FvGeometry::new(Arc::new(large())).unwrap();
    let first_order = CompSettings {
        limiter: None,
        ..CompSettings::default()
    };
    for (name, settings) in [("limited", CompSettings::default()), ("first order", first_order)] {
        same_on_all_threads(name, || {
            let mut s = solver(geom.clone(), settings);
            for _ in 0..3 {
                s.step(s.max_dt()).unwrap();
            }
            numbers(&s)
        });
    }
    let sector = annulus_3d_sector(40, 36, 30, 0.3, 1.0, 0.5, 0.7, Grading::Uniform).unwrap();
    assert!(sector.n_cells() > SERIAL_LEN);
    let geom = FvGeometry::new(Arc::new(sector)).unwrap();
    same_on_all_threads("coupled sector", || {
        let start = |x: Vec3| Prim {
            rho: 1.0 + 0.1 * (4.0 * x[2]).sin(),
            u: [-0.1 * x[1], 0.1 * x[0], 0.05],
            p: 1.0 + 0.1 * (3.0 * x[0]).cos(),
        };
        let mut s = CompressibleSolver::new(geom.clone(), Gas { gamma: 1.4 }, CompSettings::default(), start).unwrap();
        s.couple_rotational_pairs().unwrap();
        for _ in 0..2 {
            s.step(s.max_dt()).unwrap();
        }
        numbers(&s)
    });
}

/// The points of `mesh` bent by a smooth map.
fn bent(mesh: &Mesh) -> Vec<Vec3> {
    let bend = |p: &Vec3| [p[0] + 0.05 * p[1] * p[2], p[1] * (1.0 + 0.1 * p[0]), p[2] - 0.03 * p[0]];
    mesh.points().iter().map(bend).collect()
}

/// The mesh built from its topology with all checks, as before F-1594.
fn anew(mesh: &Mesh, points: Vec<Vec3>) -> rcfd_core::Result<Mesh> {
    let mut topology = mesh.topology().clone();
    topology.points = points;
    Mesh::from_topology(topology)
}

#[test]
fn b3_a_moved_mesh_is_the_mesh_built_anew() {
    let hexahedra = annulus_3d_sector(5, 4, 3, 0.3, 1.0, 0.5, 0.7, Grading::Uniform).unwrap();
    for mesh in [tet_box(4), hexahedra] {
        let (moved, new) = (
            moved_mesh(&mesh, bent(&mesh)).unwrap(),
            anew(&mesh, bent(&mesh)).unwrap(),
        );
        assert_eq!(moved.topology(), new.topology());
        assert_eq!(moved.n_cells(), new.n_cells());
        for c in 0..new.n_cells() {
            assert_eq!(moved.cell_faces(c), new.cell_faces(c));
        }
        let of = |m: &Mesh| {
            let vectors = [m.face_area_vectors(), m.face_centres(), m.cell_centres()].concat();
            let mut all = vectors.concat();
            all.extend(m.cell_volumes());
            all
        };
        assert_eq!(differ(&of(&moved), &of(&new)), 0, "values with other bits");
        assert!(differ(&of(&moved), &of(&mesh)) > 0, "the points did not move");
    }
}

#[test]
fn b4_a_moved_mesh_is_refused_with_the_message_of_a_new_one() {
    let mesh = tet_box(3);
    // the mesh mirrored: every cell is inside out
    let mirrored: Vec<Vec3> = mesh.points().iter().map(|p| [-p[0], p[1], p[2]]).collect();
    // one inner point pulled through the cells round it
    let mut pulled = mesh.points().to_vec();
    let inner = pulled
        .iter()
        .position(|p| p.iter().all(|x| *x > 0.1 && *x < 0.9))
        .unwrap();
    pulled[inner] = [0.95, 0.9, 0.85];
    for points in [mirrored, pulled] {
        let new = anew(&mesh, points.clone()).unwrap_err().to_string();
        assert!(new.contains("non-positive volume"), "{new}");
        let moved = moved_mesh(&mesh, points).unwrap_err().to_string();
        assert_eq!(moved, new);
    }
    let short = moved_mesh(&mesh, vec![[0.0; 3]; 2]).unwrap_err().to_string();
    assert!(short.contains("moved_mesh: 2 points given for a mesh of 64"), "{short}");
}

#[test]
fn b5_the_kept_smoothing_gives_the_points_of_a_new_one() {
    let mesh = tet_box(5);
    let mut tech = technique(&mesh, SmoothingMethod::Laplacian);
    let methods = [
        SmoothingMethod::Laplacian,
        SmoothingMethod::InverseDistance(1.0),
        SmoothingMethod::InverseVolume(1.5),
        SmoothingMethod::InverseDistance(2.0),
    ];
    for method in methods {
        // the same technique goes on with another method
        tech.method = method;
        for t in [0.1, 0.3] {
            let map = pose(t);
            let mut prescribed = vec![[0.0; 3]; mesh.n_points()];
            for q in patch_points(&mesh, "xmax").unwrap() {
                let p = mesh.points()[q];
                prescribed[q] = vec3::sub(map.map_point(p), p);
            }
            let new = smooth_displacement(&tech.geom0, &tech.classes, &prescribed, method, &tech.control).unwrap();
            let new: Vec<Vec3> = mesh
                .points()
                .iter()
                .zip(&new.displacement)
                .map(|(p, d)| vec3::add(*p, *d))
                .collect();
            let kept = tech.points(&map).unwrap();
            assert_eq!(
                differ(kept.iter().flatten(), new.iter().flatten()),
                0,
                "{method:?} at {t}: values with other bits"
            );
        }
    }
}
