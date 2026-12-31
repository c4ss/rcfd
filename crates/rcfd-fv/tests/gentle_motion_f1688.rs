//! F-1688 (ADR 1772): the displacement of a stretched mesh is solved until its cells stand still. A poppet goes 6 mm in a port; no
//! flow, the motion of the mesh alone.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::fsi::WallPressure;
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::SolveControl;
use rcfd_mesh::motion::{face_pyramids, worst_cell};
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::surface_remesh::SizeField;
use rcfd_mesh::surface_volume::{orient_shells, volume_mesh, VolumeOptions};
use rcfd_mesh::Mesh;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::sync::Arc;
use SmoothingMethod::{InverseDistance, InverseVolume, Laplacian};

/// The way of the poppet [m].
const WAY: f64 = 6e-3;
/// P1: the smallest share of its first size that a cell keeps.
const KEPT: f64 = 0.4;
/// P2: the same with `InverseVolume(1.0)` on every mesh of the row.
const KEPT_EVERYWHERE: f64 = 0.05;
/// P3 and P4: distance of a point from its place, over the way.
const PLACE: f64 = 1e-9;

/// Turns the line of `(r, z, tag of the piece after it)` in mm round the z axis; it starts and ends there.
fn revolve(s: &mut TriSurface, line: &[(f64, f64, u32)]) {
    const AROUND: usize = 48;
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for &(r, z, _) in line {
        let around = if r == 0.0 { 1 } else { AROUND };
        let from = s.points.len();
        s.points.extend((0..around).map(|i| {
            let a = TAU * i as f64 / around as f64;
            [1e-3 * r * a.cos(), 1e-3 * r * a.sin(), 1e-3 * z]
        }));
        rows.push((from..from + around).collect());
    }
    for (w, &(_, _, tag)) in rows.windows(2).zip(line) {
        let at = |row: &[usize], i: usize| row[i % row.len()];
        for i in 0..AROUND {
            let [a, b, c, d] = [at(&w[0], i), at(&w[0], i + 1), at(&w[1], i + 1), at(&w[1], i)];
            for t in [[a, b, c], [a, c, d]] {
                if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
                    s.tris.push(t);
                    s.tags.push(tag);
                }
            }
        }
    }
}

/// A port of 24 mm into a chamber of 70 mm, and 3 mm below its rim the head of a poppet, 30 mm wide and 3 mm thick, with its stem;
/// tetrahedra, `fine` [m] near the poppet and its way.
fn poppet(fine: f64) -> Mesh {
    let mut s = TriSurface::new(Vec::new(), Vec::new());
    let room = [
        (0.0, -40.0, 1),
        (35.0, -40.0, 2),
        (35.0, 0.0, 2),
        (12.0, 0.0, 2),
        (12.0, 30.0, 0),
        (0.0, 30.0, 0),
    ];
    let valve = [
        (0.0, -6.0),
        (15.0, -6.0),
        (15.0, -3.0),
        (3.0, -3.0),
        (3.0, 7.0),
        (0.0, 7.0),
    ];
    revolve(&mut s, &room);
    revolve(&mut s, &valve.map(|(r, z)| (r, z, 3)));
    orient_shells(&mut s);
    let size = SizeField::Min(vec![
        SizeField::Uniform(7e-3),
        SizeField::Box {
            lo: [-0.018, -0.018, -0.016],
            hi: [0.018, 0.018, 0.012],
            h: fine,
        },
    ]);
    let names = [(0, "inlet"), (1, "outlet"), (2, "wall"), (3, "valve")].map(|(t, n)| (t, n.to_string()));
    let volume = volume_mesh(&s, &BTreeMap::from(names), &VolumeOptions::new(size)).unwrap();
    println!("{fine} m: {} cells", volume.mesh.n_cells());
    volume.mesh
}

/// The valve moves, everything else stays.
fn technique(mesh: &Mesh, method: SmoothingMethod) -> MovingMesh {
    let class = |name: &str| match name {
        "valve" => PatchClass::Prescribed,
        _ => PatchClass::Fixed,
    };
    MovingMesh::new(
        mesh.clone(),
        FvGeometry::new(Arc::new(mesh.clone())).unwrap(),
        false,
        vec!["valve".into()],
        Vec::new(),
        Vec::new(),
        mesh.patches().iter().map(|p| class(&p.name)).collect(),
        method,
        // as the case tree sets it with its default tolerance
        SolveControl {
            tol_abs: 1e-16,
            tol_rel: 1e-12,
            max_iter: 5000,
        },
        Vec::new(),
        1.0,
        0.0,
        WallPressure::Extrapolated,
    )
}

fn down(way: f64) -> RigidMap {
    RigidMap::AxisAngle {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: 0.0,
        translation: [0.0, 0.0, -way],
    }
}

/// The smallest share of its first size that a cell has left on the way down.
fn squeeze(mesh: &Mesh, method: SmoothingMethod) -> f64 {
    let tech = technique(mesh, method);
    let first = face_pyramids(mesh, mesh.points());
    let mut least = f64::INFINITY;
    for part in [0.25, 0.5, 0.75, 1.0] {
        let points = tech.points(&down(part * WAY)).unwrap();
        assert_eq!(tech.unsettled(), 0.0, "{method:?}");
        least = least.min(worst_cell(mesh, &first, &face_pyramids(mesh, &points)).1);
    }
    println!("{method:?}: {least:.3}");
    least
}

fn farthest(a: &[Vec3], b: &[Vec3]) -> f64 {
    let gaps = a.iter().zip(b).map(|(x, y)| vec3::norm(vec3::sub(*x, *y)));
    gaps.fold(0.0, f64::max)
}

#[test]
fn p1_the_poppet_goes_its_whole_way() {
    let mesh = poppet(1.8e-3);
    for method in [InverseVolume(1.0), InverseDistance(1.0), InverseDistance(2.0)] {
        let least = squeeze(&mesh, method);
        assert!(least >= KEPT, "P1 {method:?}: {least:.3}");
    }
    // the control: with the default the cells at the rim of the poppet are pressed flat (amendment 2)
    let least = squeeze(&mesh, Laplacian);
    assert!(least <= KEPT / 4.0, "P1, the control: {least:.3}");
}

#[test]
fn p2_inverse_volume_serves_coarse_and_fine_meshes() {
    for fine in [2.5e-3, 1.8e-3, 1.4e-3, 1.2e-3, 1e-3] {
        let mesh = poppet(fine);
        let least = squeeze(&mesh, InverseVolume(1.0));
        assert!(least >= KEPT_EVERYWHERE, "P2 at {fine} m: {least:.3}");
        // no limit: these turn cells over at the still rim of the port on some of the meshes
        squeeze(&mesh, InverseDistance(1.0));
        squeeze(&mesh, InverseDistance(2.0));
    }
}

#[test]
fn p3_p4_the_points_do_not_depend_on_the_tolerance_or_on_how_often_it_is_solved() {
    let mesh = poppet(2.5e-3);
    for method in [
        InverseVolume(2.0),
        InverseDistance(1.0),
        InverseDistance(2.0),
        InverseDistance(3.0),
    ] {
        let given = technique(&mesh, method);
        let mut tight = technique(&mesh, method);
        tight.control.tol_rel = 1e-28;
        let mut once = technique(&mesh, method);
        once.set_one_solve_per_motion(true);
        for way in [0.3 * WAY, WAY] {
            let points = given.points(&down(way)).unwrap();
            let far = farthest(&points, &tight.points(&down(way)).unwrap());
            let apart = farthest(&points, &once.points(&down(way)).unwrap());
            println!("{method:?} at {way:.4} m: tolerance {far:.1e} m, one solve {apart:.1e} m");
            assert!(far <= PLACE * WAY, "P3 {method:?}: {far:.3e} m");
            assert!(apart <= PLACE * WAY, "P4 {method:?}: {apart:.3e} m");
        }
        assert_eq!(once.unit_solves(), 1);
        assert_eq!(once.unsettled(), 0.0);
    }
}

#[test]
fn p5_a_solve_that_ends_too_early_says_so() {
    let mesh = poppet(2.5e-3);
    for method in [Laplacian, InverseVolume(1.0), InverseDistance(2.0)] {
        for once in [false, true] {
            let mut tech = technique(&mesh, method);
            tech.set_one_solve_per_motion(once);
            tech.control.max_iter = 5;
            tech.points(&down(WAY)).unwrap();
            let left = tech.unsettled();
            println!("{method:?}, once {once}: {left:.1e} left after 5 iterations");
            assert!(left > 1e-12 && left.is_finite(), "P5 {method:?}: {left:.3e}");
        }
    }
}
