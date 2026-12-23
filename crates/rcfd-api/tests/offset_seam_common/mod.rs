// Shared by the two test files of ADR 1368: vectors, seam pairs and the native mesh file.

use rcfd_fv::FvGeometry;
use rcfd_mesh::Mesh;

pub type V3 = [f64; 3];

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

/// `a` turned by `angle` about the z axis.
pub fn turn(a: V3, angle: f64) -> V3 {
    let (s, c) = angle.sin_cos();
    [c * a[0] - s * a[1], s * a[0] + c * a[1], a[2]]
}

/// The seam pairs `(f, g, angle)` as the solver pairs them: turning `f` by `angle` gives `g`.
pub fn pairs(geom: &FvGeometry, sector: f64) -> Vec<(usize, usize, f64)> {
    let lo = geom.mesh.patch("seam_lo").unwrap().faces();
    let list = geom.periodic_pairs().unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(list.len(), lo.len(), "every seam face has a partner");
    list.iter()
        .map(|p| (p.f, p.g, if lo.contains(&p.f) { sector } else { -sector }))
        .collect()
}

pub fn write_native(file: &std::path::Path, mesh: Mesh) {
    let native = rcfd_io::native_mesh::NativeMesh {
        mesh: Some(mesh),
        ..Default::default()
    };
    rcfd_io::native_mesh::write_file(file, &native).unwrap();
}
