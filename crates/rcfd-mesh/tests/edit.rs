//! Registered checks E1 to E5 of ADR 0018 (F-231): mesh transforms, merge and copy, extrusion,
//! orientation repair and patch operations. Limits are those registered in the ADR.

use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::edit::{merge_meshes, merge_patches, separate_patch, Affine};
use rcfd_mesh::gen::{box_2d, box_mesh, cylinder_ogrid, warp, Grading};
use rcfd_mesh::mesh::Mesh;
use rcfd_mesh::quality::compute_metrics;

const U: [Grading; 3] = [Grading::Uniform; 3];

fn rel(a: f64, b: f64, tol: f64, what: &str) {
    assert!(
        (a - b).abs() <= tol * b.abs().max(1e-300),
        "{what}: {a} vs {b} (rel tol {tol})"
    );
}

fn patch_area(m: &Mesh, name: &str) -> f64 {
    m.patch(name)
        .unwrap_or_else(|| panic!("no patch {name}"))
        .faces()
        .map(|f| vec3::norm(m.face_area_vectors()[f]))
        .sum()
}

fn bases() -> Vec<(&'static str, Mesh)> {
    let graded = box_mesh(
        [4, 3, 2],
        [2.0, 1.5, 1.0],
        [Grading::Expansion(3.0), Grading::Uniform, Grading::Uniform],
    )
    .unwrap();
    let warped = warp(&graded, |p| {
        [
            p[0] + 0.1 * (2.0 * std::f64::consts::PI * p[1]).sin(),
            p[1],
            p[2] + 0.05 * p[0] * p[1],
        ]
    })
    .unwrap();
    vec![
        ("warped graded box", warped),
        (
            "o-grid",
            cylinder_ogrid(16, 4, 1.0, 2.0, Grading::Uniform, 1.0).unwrap(),
        ),
        ("unit-spaced box", box_mesh([2, 2, 2], [2.0, 2.0, 2.0], U).unwrap()),
    ]
}

fn maps() -> Vec<(&'static str, Affine, bool, f64)> {
    // (name, map, rigid-or-uniform (dimensionless measures invariant), uniform scale factor squared for areas)
    let rot = Affine::rotation([1.0, 2.0, 3.0], 0.7, [0.3, -0.2, 0.5]).unwrap();
    let sc = Affine::scaling([2.5, 2.5, 2.5]);
    let mir_x = Affine::mirror([1.0, 0.0, 0.0], [0.0, 0.0, 0.0]).unwrap();
    let mir_g = Affine::mirror([1.0, -2.0, 0.5], [0.2, 0.1, -0.3]).unwrap();
    let comp = rot.then(&sc).then(&Affine::translation([1.0, -2.0, 3.0]));
    vec![
        ("translation", Affine::translation([3.0, -1.5, 0.25]), true, 1.0),
        ("rotation", rot, true, 1.0),
        ("uniform scale 2.5", sc, true, 6.25),
        ("anisotropic scale", Affine::scaling([2.0, 0.5, 3.0]), false, 0.0),
        ("mirror x", mir_x, true, 1.0),
        ("mirror general plane", mir_g, true, 1.0),
        ("rotation then scale then translation", comp, true, 6.25),
    ]
}

/// Registered limit (ADR 0018 E1): the existing non-orthogonality is unchanged by rigid and uniform maps to
/// 1e-9 (absolute below 1 degree, relative above). This was first a known miss (1.479e-6 degrees) because
/// `compute_metrics` evaluated `acos(cos)`, conditioning 1/sin(angle); it now uses `atan2(|d x n|, d . n)` and the
/// assertion below is the registered one, unchanged. See docs/mesh-quality.md (post-hoc note).
#[test]
fn e1_non_orthogonality_invariance() {
    for (bname, base) in bases() {
        for (mname, a, invariant, _) in maps() {
            if !invariant {
                continue;
            }
            let m = transform_checked(&base, &a, bname, mname);
            let (m0, m1) = (compute_metrics(&base), compute_metrics(&m));
            for (x, y) in m0.non_orthogonality.iter().zip(&m1.non_orthogonality) {
                assert!(
                    (x - y).abs() <= 1e-9 * x.abs().max(1.0),
                    "{bname} / {mname}: non-orthogonality {x} vs {y}"
                );
            }
        }
    }
}

/// Diagnosis (print only, no pass criterion), kept as a record: before the atan2 form the change was rounding noise of
/// order sqrt(machine epsilon) in radians (1.479e-6 degrees, ADR results); it is now 3.5e-13 degrees.
#[test]
fn e1_non_orthogonality_noise_diagnosis() {
    let mut worst = 0.0f64;
    for (bname, base) in bases() {
        for (mname, a, invariant, _) in maps() {
            if !invariant {
                continue;
            }
            let m = transform_checked(&base, &a, bname, mname);
            let (m0, m1) = (compute_metrics(&base), compute_metrics(&m));
            for (x, y) in m0.non_orthogonality.iter().zip(&m1.non_orthogonality) {
                worst = worst.max((x - y).abs());
            }
        }
    }
    println!("E1 worst non-orthogonality change {worst:.3e} degrees");
}

fn transform_checked(base: &Mesh, a: &Affine, bname: &str, mname: &str) -> Mesh {
    let m = rcfd_mesh::edit::transform_mesh(base, a).unwrap_or_else(|e| panic!("{bname} / {mname}: {e}"));
    m.validate().unwrap();
    assert_eq!(m.owner(), base.owner());
    assert_eq!(m.neighbour(), base.neighbour());
    assert_eq!(m.patches(), base.patches());
    if a.det() < 0.0 {
        for f in 0..base.n_faces() {
            let mut rev: Vec<usize> = base.face_points(f).to_vec();
            rev.reverse();
            assert_eq!(
                m.face_points(f),
                &rev[..],
                "{bname} / {mname}: loop of face {f} not reversed"
            );
        }
    }
    m
}

#[test]
fn e1_closed_form_patch_areas_after_anisotropic_scaling() {
    let b = box_mesh([2, 2, 2], [2.0, 1.5, 1.0], U).unwrap();
    let m = rcfd_mesh::edit::transform_mesh(&b, &Affine::scaling([2.0, 0.5, 3.0])).unwrap();
    rel(patch_area(&m, "xmin"), 1.5 * 1.0 * 0.5 * 3.0, 1e-12, "xmin");
    rel(patch_area(&m, "ymin"), 2.0 * 1.0 * 2.0 * 3.0, 1e-12, "ymin");
    rel(patch_area(&m, "zmin"), 2.0 * 1.5 * 2.0 * 0.5, 1e-12, "zmin");
    assert!(rcfd_mesh::edit::transform_mesh(&b, &Affine::scaling([1.0, 0.0, 1.0])).is_err());
}

#[test]
fn e5_patch_operations() {
    let mut base = box_mesh([4, 3, 2], [4.0, 3.0, 2.0], U).unwrap();
    let ymin = base.patch("ymin").unwrap().faces().next().unwrap();
    let zmax = base.patch("zmax").unwrap().faces().nth(3).unwrap();
    base.add_face_zone("fz", vec![ymin, zmax]).unwrap();
    let merged = merge_patches(&base, &["ymin", "ymax"], "ywalls").unwrap();
    let w = merged.patch("ywalls").unwrap();
    assert_eq!(
        w.size,
        base.patch("ymin").unwrap().size + base.patch("ymax").unwrap().size
    );
    rel(
        patch_area(&merged, "ywalls"),
        patch_area(&base, "ymin") + patch_area(&base, "ymax"),
        1e-12,
        "area",
    );
    assert!(merged.patch("ymin").is_none() && merged.patch("ymax").is_none());
    assert_eq!(merged.cell_volumes(), base.cell_volumes(), "cell volumes");
    assert_eq!(merged.n_internal_faces(), base.n_internal_faces());
    // face zone entries point at faces with the same centres
    let mut before: Vec<Vec3> = base.face_zones()[0]
        .ids
        .iter()
        .map(|&f| base.face_centres()[f])
        .collect();
    let mut after: Vec<Vec3> = merged.face_zones()[0]
        .ids
        .iter()
        .map(|&f| merged.face_centres()[f])
        .collect();
    before.sort_by(|a, b| a.partial_cmp(b).unwrap());
    after.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(before, after);
    // separate it again
    let sep = separate_patch(&merged, "ywalls").unwrap();
    assert_eq!(sep.patches().len(), merged.patches().len() + 1);
    let (a0, a1) = (patch_area(&sep, "ywalls_0"), patch_area(&sep, "ywalls_1"));
    rel(a0, patch_area(&base, "ymin"), 1e-12, "component 0");
    rel(a1, patch_area(&base, "ymax"), 1e-12, "component 1");
    let boundary_area = |m: &Mesh| m.patches().iter().map(|p| patch_area(m, &p.name)).sum::<f64>();
    rel(boundary_area(&sep), boundary_area(&base), 1e-12, "round trip total");
    assert_eq!(sep.n_boundary_faces(), base.n_boundary_faces());
    // gapped two-box merge: zmin has two components
    let unit = box_mesh([2, 2, 2], [1.0, 1.0, 1.0], U).unwrap();
    let far = rcfd_mesh::edit::transform_mesh(&unit, &Affine::translation([1.5, 0.0, 0.0])).unwrap();
    let g = merge_meshes(&unit, &far, 1e-9).unwrap();
    let s = separate_patch(&g, "zmin").unwrap();
    rel(patch_area(&s, "zmin_0"), 1.0, 1e-12, "zmin_0");
    rel(patch_area(&s, "zmin_1"), 1.0, 1e-12, "zmin_1");
    // a connected patch is returned unchanged
    let same = separate_patch(&base, "zmin").unwrap();
    assert_eq!(same.content_hash(), base.content_hash());
    // periodic patches are refused
    let p = box_2d(4, 4, 1.0, 1.0, true, false).unwrap();
    let cyc: Vec<&str> = p
        .patches()
        .iter()
        .filter(|q| q.periodic_with.is_some())
        .map(|q| q.name.as_str())
        .collect();
    assert_eq!(cyc.len(), 2);
    assert!(merge_patches(&p, &cyc, "both").is_err());
    assert!(separate_patch(&p, cyc[0]).is_err());
}
