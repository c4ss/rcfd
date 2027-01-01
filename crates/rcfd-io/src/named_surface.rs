//! A surface with named regions from any file that holds one (F-1571, ADR 1675 D1), **in the length of the file**: no
//! unit is applied, so that a place can be found again in the drawing.

use crate::common::{finish_import, SurfaceImport};
use crate::vtk::read_point_array;
use crate::{gltf, obj, stl};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::SolidMesh;
use rcfd_mesh::surface::TriSurface;
use rcfd_mesh::Mesh;
use std::collections::HashMap;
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

/// Whether the extension of `path` is one of a surface: `stl`, `obj`, `gltf`, `glb`.
pub fn is_surface(path: &Path) -> bool {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
    matches!(ext.as_deref(), Some("stl" | "obj" | "gltf" | "glb"))
}

/// The surface file `path` with the content `bytes`: one region per solid, object or node. `beside` gives the content of a
/// file that a glTF names relative to its own folder.
pub fn from_bytes(path: &Path, bytes: &[u8], beside: impl FnMut(&str) -> Result<Vec<u8>>) -> Result<SurfaceImport> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
    // the factor of "m" is 1
    match ext.as_deref() {
        Some("stl") => {
            let mut all = Named::default();
            for s in &stl::read_bytes(bytes)? {
                let name = s.name.trim();
                all.add(if name.is_empty() { "solid" } else { name }, &s.triangles);
            }
            all.finish("STL")
        }
        Some("obj") => obj::read_bytes(bytes, "m", &obj::ObjOptions::default()),
        Some("gltf" | "glb") => gltf::read_bytes(bytes, "m", beside),
        _ => Err(Error::Io(format!("{} is not a surface file", path.display()))),
    }
}

/// The surface file `path`, if it is one ([`is_surface`]).
pub fn read_file(path: impl AsRef<Path>) -> Option<Result<SurfaceImport>> {
    let path = path.as_ref();
    is_surface(path).then(|| {
        let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase());
        if matches!(ext.as_deref(), Some("gltf" | "glb")) {
            return gltf::read_file(path, "m");
        }
        crate::guard::check_file_size(std::fs::metadata(path)?.len() as usize, "surface")?;
        from_bytes(path, &std::fs::read(path)?, gltf::no_external)
            .map_err(|e| Error::Io(format!("{}: {e}", path.display())))
    })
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

/// The outer faces of a solid mesh, its nodes moved by `displacement` (3 per node) if there is one (ADR 1675 D13): one
/// region per surface set, a face of several sets in the smallest of them, a face of none in `rest`. A face with mid-edge
/// nodes is cut at them.
pub fn of_solid(mesh: &SolidMesh, displacement: Option<&[f64]>) -> Result<SurfaceImport> {
    let mut points = mesh.nodes().to_vec();
    if let Some(d) = displacement {
        if d.len() != 3 * points.len() {
            return Err(Error::Mesh(format!(
                "the displacement has {} values, the mesh {} nodes: it is not of this case",
                d.len(),
                points.len()
            )));
        }
        for (p, d) in points.iter_mut().zip(d.chunks_exact(3)) {
            (0..3).for_each(|k| p[k] += d[k]);
        }
    }
    let mut sets: Vec<(&str, &[FaceRef])> = mesh
        .surface_set_names()
        .filter_map(|n| Some((n, mesh.surface_set(n)?)))
        .collect();
    sets.sort_by_key(|(name, faces)| (faces.len(), *name));
    let mut of_face = HashMap::new();
    for (name, faces) in sets {
        for f in faces {
            of_face.entry((f.element, f.face)).or_insert(name);
        }
    }
    let mut all = Named::default();
    for faces in mesh.face_incidence().values() {
        let &[f] = &faces[..] else { continue };
        let n = mesh.face_nodes(f);
        let corners = mesh.element_kind(f.element).corners_of_face(f.face);
        let at = |i: usize| points[n[i]];
        let mut tris = Vec::new();
        let inside: Vec<usize> = if n.len() == 2 * corners {
            // a corner with the middles of its two edges, all round; the middles are left
            tris.extend((0..corners).map(|k| [at(k), at(corners + k), at(corners + (k + corners - 1) % corners)]));
            (corners..2 * corners).collect()
        } else {
            (0..corners).collect()
        };
        tris.extend((2..inside.len()).map(|k| [at(inside[0]), at(inside[k - 1]), at(inside[k])]));
        all.add(of_face.get(&(f.element, f.face)).copied().unwrap_or("rest"), &tris);
    }
    all.finish("solid mesh")
}

/// The array `displacement` of the `.vtu` text of a solid run.
pub fn displacement(vtu: &str) -> Result<Vec<f64>> {
    match read_point_array(vtu, "displacement")? {
        (3, values) => Ok(values),
        (n, _) => Err(Error::Io(format!("vtu: 'displacement' has {n} components, not 3"))),
    }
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
