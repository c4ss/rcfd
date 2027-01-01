//! F-1722 (ADR 1787): the solve of the mesh displacement has the bits of one thread at any number of threads. K1 its sweeps
//! stay on one thread where the bands of the tiles are narrow, and grids keep their tiles; K2 points and iterations are equal
//! below and above the size from which the products use the pool; K3 `alone` holds for its thread and ends with its call.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use rcfd_fv::diffusion::laplacian;
use rcfd_fv::smoothing::SmoothingMethod;
use rcfd_fv::{FvGeometry, VectorField};
use rcfd_linalg::rows::FaceRows;
use rcfd_linalg::vecops::{alone, run_serial, SERIAL_LEN};
use rcfd_linalg::Ic0;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use std::sync::Arc;

fn on_threads<R: Send>(n: usize, f: impl FnOnce() -> R + Send) -> R {
    let pool = rayon::ThreadPoolBuilder::new().num_threads(n).build().unwrap();
    pool.install(f)
}

/// Whether the products of a Laplacian on `mesh` use the pool, and whether the sweeps of its factor run in tiles.
fn parallel(mesh: Mesh) -> (bool, bool) {
    let geom = FvGeometry::new(Arc::new(mesh)).unwrap();
    let field = VectorField::uniform("d", &geom, [0.0; 3]);
    let bc = field.boundary_coeffs(&geom, 0);
    let mut m = laplacian(&geom, &vec![1.0; geom.mesh.n_faces()], &bc, None);
    m.a.diag.iter_mut().for_each(|d| *d += 1.0);
    (
        FaceRows::for_short_loops(&m.a.addr).is_some(),
        Ic0::new(&m.a).in_tiles(),
    )
}

#[test]
fn k1_narrow_bands_are_swept_on_one_thread() {
    on_threads(4, || {
        assert_eq!(parallel(bench::tet_box(26)), (true, false), "tetrahedra");
        assert_eq!(
            parallel(box_mesh([46; 3], [1.0; 3], [Grading::Uniform; 3]).unwrap()),
            (true, true),
            "boxes"
        );
    });
}

#[test]
fn k2_the_points_have_the_bits_of_one_thread() {
    for n in [20, 26] {
        let mesh = bench::tet_box(n);
        assert!(
            mesh.n_cells() > SERIAL_LEN,
            "the vector loops would stay on one thread by their length"
        );
        for method in [SmoothingMethod::Laplacian, SmoothingMethod::InverseVolume(1.0)] {
            let tech = bench::technique(&mesh, method);
            let points = |threads| on_threads(threads, || tech.points(&bench::pose(0.1)).unwrap());
            let one = points(1);
            for threads in [2, 4] {
                let pairs = points(threads).into_iter().flatten().zip(one.iter().flatten());
                let differ = pairs.filter(|(a, b)| a.to_bits() != b.to_bits()).count();
                println!(
                    "K2 {} cells, {method:?}, {threads} threads: {differ} values differ",
                    mesh.n_cells()
                );
                assert_eq!(differ, 0);
            }
        }
    }
}

#[test]
fn k3_alone_holds_for_its_thread_and_ends_with_its_call() {
    let long = SERIAL_LEN + 1;
    on_threads(4, || {
        assert!(!run_serial(long));
        alone(|| {
            assert!(run_serial(long));
            alone(|| assert!(run_serial(long)));
            assert!(run_serial(long), "the inner call has not ended the outer one");
            let elsewhere = std::thread::spawn(move || on_threads(4, move || run_serial(long)));
            assert!(!elsewhere.join().unwrap(), "another thread is not meant");
        });
        assert!(!run_serial(long));
        let broken = std::panic::catch_unwind(|| alone(|| panic!("on purpose")));
        assert!(broken.is_err() && !run_serial(long), "it ends with a panic too");
    });
}
