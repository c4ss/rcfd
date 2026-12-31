//! F-1600 (ADR 1685), rows C1 to C6 and C10: a stretched mesh that solves its smoothing once per direction of motion has the
//! points of a solve at every step, conserves as before, does not depend on what was asked before, and solves anew when what the
//! fields were made for has changed.

#[allow(dead_code)]
#[path = "../../rcfd-api/examples/moving_compressible_bench.rs"]
mod bench;

use bench::{solver, technique, tet_box};
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::compressible::{CompBc, CompSettings, CompressibleSolver, Gas, Prim};
use rcfd_fv::motion_mesh::{MovingMesh, RigidMap};
use rcfd_fv::sixdof::{Placement, QUAT_IDENTITY};
use rcfd_fv::smoothing::{PatchClass, SmoothingMethod};
use rcfd_fv::FvGeometry;
use rcfd_linalg::vecops::SERIAL_LEN;
use rcfd_mesh::motion::{cell_swept_sum, moved_mesh, patch_points, swept_volumes};
use rcfd_mesh::Mesh;
use std::sync::Arc;

/// C1: distance of a point over the largest displacement of a wall point.
const PLACE: f64 = 1e-9;
/// C4: swept volume over cell volume, and the change of a uniform gas.
const CONSERVED: f64 = 1e-12;

const METHODS: [SmoothingMethod; 3] = [
    SmoothingMethod::Laplacian,
    SmoothingMethod::InverseDistance(1.0),
    SmoothingMethod::InverseVolume(1.0),
];

/// Motion A: a shift along x.
fn shift(x: f64) -> RigidMap {
    turn_and_shift([0.0; 3], [0.0, 0.0, 1.0], 0.0, [x, 0.0, 0.0])
}

fn turn_and_shift(origin: Vec3, axis: Vec3, angle: f64, translation: Vec3) -> RigidMap {
    RigidMap::AxisAngle {
        origin,
        axis,
        angle,
        translation,
    }
}

/// Motion B: a shift along all axes and a turn about a tilted axis that does not pass the middle of the wall.
fn both(angle: f64, size: f64) -> RigidMap {
    turn_and_shift(
        [0.7, 0.3, 0.6],
        [1.0, -0.5, 0.4],
        angle,
        [0.1 * size, -0.07 * size, 0.04 * size],
    )
}

/// The poses of motion A and of motion B.
fn poses() -> [[RigidMap; 5]; 2] {
    [
        [-0.1, 0.02, 0.15, -0.3, 0.07].map(shift),
        [(0.05, 1.0), (-0.3, 0.4), (0.8, -1.0), (2.5, 2.0), (-1.7, 0.1)].map(|(a, s)| both(a, s)),
    ]
}

/// The tolerance for the inverse distance: its diffusivity is 1e12 on the moving faces, and the tolerance of the solve is a share
/// of that. At 1e-12 the points are 3.6e-4 m apart, a miss of C1, so the case tree refuses the key with it (amendment 3).
const FINE: f64 = 1e-24;

fn fitted(mesh: &Mesh, method: SmoothingMethod) -> MovingMesh {
    let mut tech = technique(mesh, method);
    if matches!(method, SmoothingMethod::InverseDistance(_)) {
        tech.control.tol_rel = FINE;
    }
    tech
}

fn once(mut tech: MovingMesh) -> MovingMesh {
    tech.set_one_solve_per_motion(true);
    tech
}

/// The number of values with other bits.
fn differ(a: &[Vec3], b: &[Vec3]) -> usize {
    assert_eq!(a.len(), b.len());
    let pairs = a.iter().flatten().zip(b.iter().flatten());
    pairs.filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

#[test]
fn c1_to_c3_the_points_are_those_of_a_solve_at_every_step() {
    let mesh = tet_box(9);
    let p0 = mesh.points();
    let held: Vec<usize> = ["xmin", "xmax"]
        .iter()
        .flat_map(|n| patch_points(&mesh, n).unwrap())
        .collect();
    let wall = patch_points(&mesh, "xmax").unwrap();
    for method in METHODS {
        for independent in [false, true] {
            for ((name, solves), poses) in [("A", 1), ("B", 5)].into_iter().zip(poses()) {
                let mut each = fitted(&mesh, method);
                each.set_independent_of_numbering(independent);
                let mut one = once(fitted(&mesh, method));
                one.set_independent_of_numbering(independent);
                let (mut far, mut moved): (f64, f64) = (0.0, 0.0);
                for map in &poses {
                    let (a, b) = (each.points(map).unwrap(), one.points(map).unwrap());
                    let gap = |(x, y): (&Vec3, &Vec3)| vec3::norm(vec3::sub(*x, *y));
                    far = a.iter().zip(&b).map(gap).fold(far, f64::max);
                    moved = wall.iter().map(|&q| gap((&a[q], &p0[q]))).fold(moved, f64::max);
                    let of = |p: &[Vec3]| held.iter().map(|&q| p[q]).collect::<Vec<_>>();
                    assert_eq!(differ(&of(&a), &of(&b)), 0, "C2 {name} {method:?}");
                }
                println!(
                    "C1 {name} {method:?} independent {independent}: {:.2e} of {moved:.3} m",
                    far / moved
                );
                assert!(
                    far <= PLACE * moved,
                    "C1 {name} {method:?}: {far:.3e} m of {moved:.3} m"
                );
                assert_eq!(one.unit_solves(), solves, "C3 {name} {method:?}");
                assert_eq!(each.unit_solves(), 0);
            }
        }
    }
}

/// Motion B of small size at the time `t`.
fn small(t: f64) -> RigidMap {
    let s = 1.0 - (6.0 * t).cos();
    both(0.05 * s, 0.5 * s)
}

/// `steps` steps of `s` with motion [`small`].
fn go(s: &mut CompressibleSolver, tech: &MovingMesh, steps: usize, mut after: impl FnMut(&Mesh, &CompressibleSolver)) {
    for _ in 0..steps {
        let dt = s.max_dt();
        let mesh = moved_mesh(&tech.mesh0, tech.points(&small(s.time + dt)).unwrap()).unwrap();
        let old = s.geom.mesh.clone();
        s.step_ale(FvGeometry::new(Arc::new(mesh)).unwrap(), dt).unwrap();
        after(&old, s);
    }
}

#[test]
fn c4_volumes_and_a_uniform_gas_are_kept() {
    let mesh = tet_box(9);
    let tech = once(technique(&mesh, SmoothingMethod::InverseDistance(1.0)));
    let gas = Prim {
        rho: 1.4,
        u: [0.3, 0.1, -0.05],
        p: 1.0,
    };
    let mut s =
        CompressibleSolver::new(tech.geom0.clone(), Gas { gamma: 1.4 }, CompSettings::default(), |_| gas).unwrap();
    for patch in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"] {
        s.set_bc(patch, CompBc::Fixed(gas)).unwrap();
    }
    let first = s.u[0];
    let (mut volume, mut change): (f64, f64) = (0.0, 0.0);
    go(&mut s, &tech, 20, |old, s| {
        let new = &s.geom.mesh;
        let swept = cell_swept_sum(old, &swept_volumes(old, new.points()));
        for (c, w) in swept.iter().enumerate() {
            let (v0, v1) = (old.cell_volumes()[c], new.cell_volumes()[c]);
            volume = volume.max((w - (v1 - v0)).abs() / v1);
        }
        for u in &s.u {
            for k in [0, 4] {
                change = change.max((u[k] / first[k] - 1.0).abs());
            }
        }
    });
    println!("C4: volume {volume:.2e}, gas {change:.2e}");
    assert_eq!(tech.unit_solves(), 5);
    assert!(volume <= CONSERVED, "C4 volume {volume:.3e}");
    assert!(change <= CONSERVED, "C4 gas {change:.3e}");
}

#[test]
fn c5_nothing_depends_on_the_steps_before() {
    let mesh = tet_box(9);
    let new = || once(technique(&mesh, SmoothingMethod::Laplacian));
    // the poses in another order, each on a technique that has seen nothing
    let [_, poses] = poses();
    let tech = new();
    let forward: Vec<_> = poses.iter().map(|m| tech.points(m).unwrap()).collect();
    for (map, points) in poses.iter().zip(&forward).rev() {
        assert_eq!(differ(&new().points(map).unwrap(), points), 0, "C5 alone");
        assert_eq!(differ(&tech.points(map).unwrap(), points), 0, "C5 again");
    }
    let tech = new();
    let backward: Vec<_> = poses.iter().rev().map(|m| tech.points(m).unwrap()).collect();
    for (a, b) in backward.iter().rev().zip(&forward) {
        assert_eq!(differ(a, b), 0, "C5 backward");
    }
    // a run handed over in the middle
    let start = || solver(new().geom0, CompSettings::default());
    let mut whole = start();
    go(&mut whole, &new(), 20, |_, _| {});
    let mut half = start();
    go(&mut half, &new(), 10, |_, _| {});
    let mut rest = solver(half.geom.clone(), CompSettings::default());
    rest.u.clone_from(&half.u);
    rest.time = half.time;
    go(&mut rest, &new(), 10, |_, _| {});
    assert_eq!(whole.time.to_bits(), rest.time.to_bits());
    assert_eq!(
        differ(whole.geom.mesh.points(), rest.geom.mesh.points()),
        0,
        "C5 points"
    );
    let other = |(a, b): (&f64, &f64)| a.to_bits() != b.to_bits();
    let gas = whole.u.iter().flatten().zip(rest.u.iter().flatten());
    assert_eq!(gas.filter(|&x| other(x)).count(), 0, "C5 gas");
}

/// A change made to a technique.
type Change = Box<dyn Fn(&mut MovingMesh)>;

#[test]
fn c6_what_the_fields_were_made_for_is_compared() {
    let mesh = tet_box(5);
    let bent: Vec<Vec3> = mesh
        .points()
        .iter()
        .map(|p| [p[0] + 0.05 * p[1] * p[2], p[1], p[2]])
        .collect();
    let bent = moved_mesh(&mesh, bent).unwrap();
    let changes: [(&str, Change); 5] = [
        ("method", Box::new(|t| t.method = SmoothingMethod::InverseDistance(1.0))),
        (
            "classes",
            Box::new(|t| {
                let i = t.mesh0.patches().iter().position(|p| p.name == "ymin").unwrap();
                t.classes[i] = PatchClass::Fixed;
            }),
        ),
        ("tolerance", Box::new(|t| t.control.tol_rel = 1e-3)),
        ("numbering", Box::new(|t| t.set_independent_of_numbering(true))),
        (
            "mesh",
            Box::new(move |t| {
                t.mesh0 = bent.clone();
                t.geom0 = FvGeometry::new(Arc::new(bent.clone())).unwrap();
            }),
        ),
    ];
    let map = both(0.3, 1.0);
    let new = || once(technique(&mesh, SmoothingMethod::Laplacian));
    for (what, change) in changes {
        let mut used = new();
        used.points(&map).unwrap();
        change(&mut used);
        let mut fresh = new();
        change(&mut fresh);
        assert_eq!(
            differ(&used.points(&map).unwrap(), &fresh.points(&map).unwrap()),
            0,
            "C6 {what}"
        );
        assert_eq!(used.unit_solves(), 10, "C6 {what}: not solved anew");
    }
    // another axis or origin asks for its own two fields; the shifts are kept
    let used = new();
    used.points(&map).unwrap();
    for (i, (origin, axis)) in [([0.7, 0.3, 0.6], [0.0, 0.0, 1.0]), ([0.0; 3], [0.0, 0.0, 1.0])]
        .into_iter()
        .enumerate()
    {
        let other = turn_and_shift(origin, axis, 0.2, [0.1, -0.07, 0.04]);
        assert_eq!(
            differ(&used.points(&other).unwrap(), &new().points(&other).unwrap()),
            0,
            "C6 axis"
        );
        assert_eq!(used.unit_solves(), 7 + 2 * i, "C6 axis");
    }
    // a body turns freely: refused, not solved in silence
    let body = RigidMap::Body(Placement {
        x_init: [0.0; 3],
        q_init: QUAT_IDENTITY,
        x: [0.1, 0.0, 0.0],
        q: QUAT_IDENTITY,
    });
    assert!(new().points(&body).unwrap_err().contains("not a body"));
}

#[test]
fn c10_the_points_do_not_depend_on_the_threads() {
    let mesh = tet_box(18);
    assert!(mesh.n_cells() > SERIAL_LEN);
    let on = |n: usize| {
        let pool = rayon::ThreadPoolBuilder::new().num_threads(n).build().unwrap();
        let tech = once(technique(&mesh, SmoothingMethod::Laplacian));
        pool.install(|| tech.points(&both(0.1, 1.0)).unwrap())
    };
    let one = on(1);
    for n in [2, 4] {
        assert_eq!(differ(&on(n), &one), 0, "C10 {n} threads");
    }
}
