//! A surface with named regions from any file that holds one (F-1571, ADR 1675 D1), **in the length of the file**: no
//! unit is applied, so that a place can be found again in the drawing.

use crate::common::{finish_import, SurfaceImport};
use crate::{gltf, obj, stl};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::Mesh;
use std::path::Path;

/// Triangles by region name; a name that comes again adds to its region.
#[derive(Default)]
struct Named {
    points: Vec<Vec3>,
    tags: Vec<u32>,
    names: Vec<String>,
}

impl Named {
    fn add(&mut self, name: &str, triangles: &[[Vec3; 3]]) {
        let tag = self.names.iter().position(|n| n == name).unwrap_or_else(|| {
            self.names.push(name.to_string());
            self.names.len() - 1
        });
        self.points.extend(triangles.iter().flatten());
        self.tags.extend(triangles.iter().map(|_| tag as u32));
    }

    fn finish(self, what: &str) -> Result<SurfaceImport> {
        let tris = (0..self.tags.len()).map(|i| [3 * i, 3 * i + 1, 3 * i + 2]).collect();
        // the merged points of a triangle list are nothing to report
        let mut s = finish_import(self.points, tris, self.tags, self.names, Vec::new(), what)?;
        s.notes.clear();
        Ok(s)
    }
}

/// The surface file `path`, if its extension is one of a surface (`stl`, `obj`, `gltf`, `glb`): one region per solid,
/// object or node.
pub fn read_file(path: impl AsRef<Path>) -> Option<Result<SurfaceImport>> {
    let path = path.as_ref();
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    match ext.as_str() {
        "stl" => Some(stl::read_file(path).and_then(|solids| {
            let mut all = Named::default();
            for s in &solids {
                let name = s.name.trim();
                all.add(if name.is_empty() { "solid" } else { name }, &s.triangles);
            }
            all.finish("STL")
        })),
        // the factor of "m" is 1
        "obj" => Some(obj::read_file(path, "m", &obj::ObjOptions::default())),
        "gltf" | "glb" => Some(gltf::read_file(path, "m")),
        _ => None,
    }
}

/// The whole boundary of a mesh: one region per patch, also the empty and cyclic ones, without which it is not closed.
pub fn of_mesh(mesh: &Mesh) -> Result<SurfaceImport> {
    let mut all = Named::default();
    for p in mesh.patches().iter().filter(|p| p.size > 0) {
        let s = stl::solid_from_patches(mesh, &p.name, &[&p.name])?;
        all.add(&p.name, &s.triangles);
    }
    all.finish("mesh")
}

/// Joins points nearer than about `length` and drops the triangles that fall together by it. The number of points and
/// triangles that went is said in the notes.
pub fn weld(s: &SurfaceImport, length: f64) -> Result<SurfaceImport> {
    if !(length.is_finite() && length > 0.0) {
        return Err(Error::Io(format!("weld length {length} is not a length above zero")));
    }
    let old = &s.surface;
    let soup: Vec<[Vec3; 3]> = (0..old.n_tris()).map(|i| old.tri_points(i)).collect();
    let joined = TriSurface::from_soup(&soup, length);
    let keep: Vec<usize> = (0..joined.n_tris())
        .filter(|&i| {
            let [a, b, c] = joined.tris[i];
            a != b && b != c && c != a
        })
        .collect();
    let mut out = s.clone();
    out.notes.push(format!(
        "points within {length} joined: {} of {} points and {} of {} triangles are left",
        joined.points.len(),
        old.points.len(),
        keep.len(),
        old.n_tris()
    ));
    out.surface.tris = keep.iter().map(|&i| joined.tris[i]).collect();
    out.surface.tags = keep.iter().map(|&i| old.tags[i]).collect();
    out.surface.points = joined.points;
    Ok(out)
}
