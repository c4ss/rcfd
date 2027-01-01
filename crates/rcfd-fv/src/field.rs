//! Cell-centred fields with per-patch boundary conditions.

use crate::bc::{Bc, BcCtx, Empty, FaceCoeffs, Periodic, ZeroGradient};
use crate::geometry::FvGeometry;
use crate::plane_fit::{Place, PlaneFace, PlaneFit};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_linalg::vecops::map_indexed;
use rcfd_mesh::PatchKind;
use std::sync::Arc;

fn default_bcs(geom: &FvGeometry) -> Vec<Box<dyn Bc>> {
    geom.mesh
        .patches()
        .iter()
        .map(|p| -> Box<dyn Bc> {
            match p.kind {
                PatchKind::Empty => Box::new(Empty),
                PatchKind::Cyclic => Box::new(Periodic),
                _ => Box::new(ZeroGradient),
            }
        })
        .collect()
}

fn patch_index(geom: &FvGeometry, name: &str) -> Result<usize> {
    geom.mesh
        .patches()
        .iter()
        .position(|p| p.name == name)
        .ok_or_else(|| Error::PathNotFound(format!("patch {name}")))
}

/// Apply a row-major 3x3 matrix to a vector.
pub fn rotate(r: &[[f64; 3]; 3], v: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| r[i][0] * v[0] + r[i][1] * v[1] + r[i][2] * v[2])
}

/// Evaluate boundary coefficients for all boundary faces (indexed `f - n_internal`).
fn eval_coeffs(
    geom: &FvGeometry,
    bcs: &[Box<dyn Bc>],
    cell: &dyn Fn(usize) -> Vec3,
    is_vector: bool,
    comp: usize,
) -> Vec<FaceCoeffs> {
    let mesh = &geom.mesh;
    let mut out = map_indexed(mesh.n_boundary_faces(), |_| FaceCoeffs {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 0.0,
    });
    for (pi, p) in mesh.patches().iter().enumerate() {
        if bcs[pi].is_empty() {
            // ADR 0943 D2b: an empty patch's coefficients are `ZeroGradient`'s (1, 0, 0, 0), the value `out` starts with
            continue;
        }
        for (local, f) in p.faces().enumerate() {
            let ctx = face_ctx(geom, bcs[pi].as_ref(), cell, is_vector, (pi, local, f));
            out[f - geom.n_internal] = bcs[pi].coeffs(&ctx, comp);
        }
    }
    out
}

/// What the condition `bc` of patch `pi` sees at its face `local`, face `f` of the mesh.
fn face_ctx(
    geom: &FvGeometry,
    bc: &dyn Bc,
    cell: &dyn Fn(usize) -> Vec3,
    is_vector: bool,
    (pi, local, f): (usize, usize, usize),
) -> BcCtx {
    let own = geom.mesh.owner();
    let partner = if bc.is_coupled() {
        let g = geom.periodic_partner[pi]
            .as_ref()
            .expect("coupled patch without partner")[local];
        let mut q = cell(own[g]);
        if let (true, Some(r)) = (is_vector, &geom.periodic_rot[pi]) {
            q = rotate(r, q);
        }
        Some((q, geom.dn[g - geom.n_internal]))
    } else {
        None
    };
    BcCtx {
        normal: geom.normal(f),
        dn: geom.dn[f - geom.n_internal],
        local_face: local,
        cell_value: cell(own[f]),
        partner,
        is_vector,
    }
}

/// The change of a field from the foot point of the cell centre on a symmetry plane to the centre of the face (ADR 1818 D2), before
/// a vector loses its normal part. `comps`: 1 for a scalar, 3 for a vector.
fn plane_change(
    geom: &FvGeometry,
    bcs: &[Box<dyn Bc>],
    cell: &dyn Fn(usize) -> Vec3,
    face: &PlaneFace,
    comps: usize,
) -> Vec3 {
    let here = cell(face.cell);
    let mut change = [0.0; 3];
    for t in &face.terms {
        let there = match t.from {
            Place::Cell(c) => cell(c),
            Place::Face(pi, local, f) => {
                let bc = bcs[pi].as_ref();
                let ctx = face_ctx(geom, bc, cell, comps == 3, (pi, local, f));
                let mut v = [0.0; 3];
                for k in 0..comps {
                    v[k] = bc.coeffs(&ctx, k).value(here[k]);
                }
                v
            }
        };
        vec3::axpy(&mut change, t.w, vec3::sub(there, here));
    }
    change
}

/// The patches of `names` on `geom`.
fn patch_indices(geom: &FvGeometry, names: &[String]) -> Result<Vec<usize>> {
    names.iter().map(|n| patch_index(geom, n)).collect()
}

/// The conditions for the patches of another mesh: face `i` of patch `p` takes the data of face `from[p][i]`.
fn on_faces(bcs: &[Box<dyn Bc>], from: &[Vec<usize>]) -> Vec<Box<dyn Bc>> {
    bcs.iter()
        .zip(from)
        .map(|(b, f)| b.on_faces(f).unwrap_or_else(|| b.clone()))
        .collect()
}

/// Cell-centred scalar field.
#[derive(Debug, Clone)]
pub struct ScalarField {
    /// Field name.
    pub name: String,
    /// Cell values.
    pub values: Vec<f64>,
    bcs: Vec<Box<dyn Bc>>,
    planes: Option<Arc<PlaneFit>>,
}

impl ScalarField {
    /// Uniform field; patches default to zero gradient (empty/cyclic by kind).
    pub fn uniform(name: &str, geom: &FvGeometry, value: f64) -> Self {
        ScalarField {
            name: name.into(),
            values: vec![value; geom.n_cells()],
            bcs: default_bcs(geom),
            planes: None,
        }
    }

    /// Take the value of the symmetry planes `patches` at the centre of the face (ADR 1818), where the condition there is a plain
    /// zero gradient. Called after the last [`ScalarField::set_bc`].
    pub fn value_at_face_centre(&mut self, geom: &FvGeometry, patches: &[String]) -> Result<()> {
        let planes = patch_indices(geom, patches)?;
        self.planes = Some(Arc::new(PlaneFit::new(geom, &self.bcs, &planes)));
        Ok(())
    }

    /// The sums of [`ScalarField::value_at_face_centre`].
    pub fn planes(&self) -> Option<&PlaneFit> {
        self.planes.as_deref()
    }

    /// Field from a function of cell centres.
    pub fn from_fn(name: &str, geom: &FvGeometry, f: impl Fn(Vec3) -> f64) -> Self {
        let mut s = Self::uniform(name, geom, 0.0);
        s.values = geom.mesh.cell_centres().iter().map(|&c| f(c)).collect();
        s
    }

    /// Assign a boundary condition to a patch by name.
    pub fn set_bc(&mut self, geom: &FvGeometry, patch: &str, bc: Box<dyn Bc>) -> Result<()> {
        let i = patch_index(geom, patch)?;
        self.bcs[i] = bc;
        Ok(())
    }

    /// Condition on patch index `i`.
    pub fn bc(&self, i: usize) -> &dyn Bc {
        self.bcs[i].as_ref()
    }

    /// This field on another mesh with the same patches (F-1509, ADR 1673): the given cell values and the same conditions, of which
    /// those with data per face take for face `i` of patch `p` the data of face `from[p][i]`.
    pub fn on_mesh(&self, values: Vec<f64>, from: &[Vec<usize>]) -> ScalarField {
        ScalarField {
            name: self.name.clone(),
            values,
            bcs: on_faces(&self.bcs, from),
            planes: None,
        }
    }

    /// Implicit coefficients for every boundary face.
    pub fn boundary_coeffs(&self, geom: &FvGeometry) -> Vec<FaceCoeffs> {
        let cell = |c: usize| [self.values[c], 0.0, 0.0];
        let mut out = eval_coeffs(geom, &self.bcs, &cell, false, 0);
        for face in self.planes.iter().flat_map(|p| &p.faces) {
            let co = &mut out[face.i];
            if (co.a, co.b, co.c, co.d) == (1.0, 0.0, 0.0, 0.0) {
                co.b = plane_change(geom, &self.bcs, &cell, face, 1)[0];
            }
        }
        out
    }

    /// Face values on boundary faces (index `f - n_internal`).
    pub fn boundary_values(&self, geom: &FvGeometry) -> Vec<f64> {
        let own = geom.mesh.owner();
        let c = self.boundary_coeffs(geom);
        map_indexed(c.len(), |i| c[i].value(self.values[own[geom.n_internal + i]]))
    }
}

/// Cell-centred vector field.
#[derive(Debug, Clone)]
pub struct VectorField {
    /// Field name.
    pub name: String,
    /// Cell values.
    pub values: Vec<Vec3>,
    /// Of a velocity: symmetry and slip planes are closed at any angle to the axes, not only along them (ADR 1406). It is kept
    /// here because every solver hands its velocity to [`crate::pressure::pressure_bc`]. Default off.
    pub oblique_closed: bool,
    bcs: Vec<Box<dyn Bc>>,
    planes: Option<Arc<PlaneFit>>,
}

impl VectorField {
    /// Uniform field.
    pub fn uniform(name: &str, geom: &FvGeometry, value: Vec3) -> Self {
        VectorField {
            name: name.into(),
            values: vec![value; geom.n_cells()],
            oblique_closed: false,
            bcs: default_bcs(geom),
            planes: None,
        }
    }

    /// Take the velocity of the symmetry planes `patches` at the centre of the face (ADR 1818). Called after the last
    /// [`VectorField::set_bc`].
    pub fn value_at_face_centre(&mut self, geom: &FvGeometry, patches: &[String]) -> Result<()> {
        let planes = patch_indices(geom, patches)?;
        self.planes = Some(Arc::new(PlaneFit::new(geom, &self.bcs, &planes)));
        Ok(())
    }

    /// The sums of [`VectorField::value_at_face_centre`].
    pub fn planes(&self) -> Option<&PlaneFit> {
        self.planes.as_deref()
    }

    /// Field from a function of cell centres.
    pub fn from_fn(name: &str, geom: &FvGeometry, f: impl Fn(Vec3) -> Vec3) -> Self {
        let mut s = Self::uniform(name, geom, [0.0; 3]);
        s.values = geom.mesh.cell_centres().iter().map(|&c| f(c)).collect();
        s
    }

    /// Assign a boundary condition to a patch by name.
    pub fn set_bc(&mut self, geom: &FvGeometry, patch: &str, bc: Box<dyn Bc>) -> Result<()> {
        let i = patch_index(geom, patch)?;
        self.bcs[i] = bc;
        Ok(())
    }

    /// Condition on patch index `i`.
    pub fn bc(&self, i: usize) -> &dyn Bc {
        self.bcs[i].as_ref()
    }

    /// This field on another mesh with the same patches, as [`ScalarField::on_mesh`].
    pub fn on_mesh(&self, values: Vec<Vec3>, from: &[Vec<usize>]) -> VectorField {
        VectorField {
            name: self.name.clone(),
            values,
            oblique_closed: self.oblique_closed,
            bcs: on_faces(&self.bcs, from),
            planes: None,
        }
    }

    /// Implicit coefficients of component `comp` for every boundary face.
    pub fn boundary_coeffs(&self, geom: &FvGeometry, comp: usize) -> Vec<FaceCoeffs> {
        let cell = |c: usize| self.values[c];
        let mut out = eval_coeffs(geom, &self.bcs, &cell, true, comp);
        for face in self.planes.iter().flat_map(|p| &p.faces) {
            let change = plane_change(geom, &self.bcs, &cell, face, 3);
            let n = face.normal;
            // only the part along the plane; the normal derivative of the coefficients stays
            out[face.i].b += change[comp] - n[comp] * vec3::dot(n, change);
        }
        out
    }

    /// Face vectors on boundary faces (index `f - n_internal`).
    pub fn boundary_values(&self, geom: &FvGeometry) -> Vec<Vec3> {
        let own = geom.mesh.owner();
        let per: Vec<Vec<FaceCoeffs>> = (0..3).map(|k| self.boundary_coeffs(geom, k)).collect();
        map_indexed(geom.mesh.n_boundary_faces(), |i| {
            let u = self.values[own[geom.n_internal + i]];
            [per[0][i].value(u[0]), per[1][i].value(u[1]), per[2][i].value(u[2])]
        })
    }

    /// Copy of component `k` as a scalar field carrying the same conditions.
    pub fn component(&self, k: usize) -> ScalarField {
        ScalarField {
            name: format!("{}_{k}", self.name),
            values: self.values.iter().map(|v| v[k]).collect(),
            bcs: self.bcs.clone(),
            planes: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bc::{FixedValue, Symmetry};
    use rcfd_mesh::gen::cavity_2d;
    use std::sync::Arc;

    #[test]
    fn scalar_boundary_values() {
        let g = FvGeometry::new(Arc::new(cavity_2d(4, 1.0).unwrap())).unwrap();
        let mut t = ScalarField::from_fn("T", &g, |c| 2.0 * c[0]);
        t.set_bc(&g, "lid", Box::new(FixedValue::scalar(9.0))).unwrap();
        let bv = t.boundary_values(&g);
        let lid = g.mesh.patch("lid").unwrap();
        for f in lid.faces() {
            assert_eq!(bv[f - g.n_internal], 9.0);
        }
        // default zero gradient on walls
        let w = g.mesh.patch("walls").unwrap();
        let f = w.start;
        assert_eq!(bv[f - g.n_internal], t.values[g.mesh.owner()[f]]);
        assert!(t.set_bc(&g, "nope", Box::new(ZeroGradient)).is_err());
        // default for the empty patch is Empty
        let pi = g.mesh.patches().iter().position(|p| p.name == "frontAndBack").unwrap();
        assert!(t.bc(pi).is_empty());
    }

    #[test]
    fn vector_symmetry_removes_normal_component() {
        let g = FvGeometry::new(Arc::new(cavity_2d(3, 1.0).unwrap())).unwrap();
        let mut u = VectorField::uniform("U", &g, [1.0, 2.0, 0.0]);
        u.set_bc(&g, "lid", Box::new(Symmetry)).unwrap();
        let bv = u.boundary_values(&g);
        for f in g.mesh.patch("lid").unwrap().faces() {
            let v = bv[f - g.n_internal];
            let n = g.normal(f);
            assert!((v[0] * n[0] + v[1] * n[1] + v[2] * n[2]).abs() < 1e-12);
            assert!((v[0] - 1.0).abs() < 1e-12); // tangential part kept (lid normal is +y)
        }
        assert_eq!(u.component(1).values.len(), 9);
    }

    #[test]
    fn periodic_default_couples_to_partner_cell() {
        use rcfd_mesh::gen::{box_mesh, Grading};
        let mut m = box_mesh([4, 1, 1], [4.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
        let mut minus = String::new();
        let mut plus = String::new();
        for p in m.patches() {
            let n = rcfd_core::vec3::unit(m.face_area_vectors()[p.start]);
            if n[0] < -0.9 {
                minus = p.name.clone();
            }
            if n[0] > 0.9 {
                plus = p.name.clone();
            }
        }
        m.set_periodic(&minus, &plus).unwrap();
        m.set_periodic(&plus, &minus).unwrap();
        let g = FvGeometry::new(Arc::new(m)).unwrap();
        let t = ScalarField::from_fn("T", &g, |c| c[0]);
        let bv = t.boundary_values(&g);
        // faces at x=0 see cells at x=0.5 and x=3.5 -> mean 2.0 (equal distances)
        let f = g.mesh.patch(&minus).unwrap().start;
        assert!((bv[f - g.n_internal] - 2.0).abs() < 1e-12, "{}", bv[f - g.n_internal]);
    }
}
