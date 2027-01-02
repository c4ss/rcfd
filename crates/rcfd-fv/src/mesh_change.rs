//! Change to another mesh during a run (F-1509, ADR 1673): cell densities are carried by the common volumes of the cells
//! ([`rcfd_mesh::overlap`]) with limited gradients, and the face flux is built anew and made to fit the mass balance.
//!
//! The solvers that change: [`crate::varden::VarDensitySolver::change_mesh`] and [`PimpleSolver::change_mesh`].

use crate::bc::FaceCoeffs;
use crate::convection::face_flux;
use crate::diffusion::laplacian;
use crate::geometry::FvGeometry;
use crate::gradient::least_squares;
use crate::pimple::PimpleSolver;
use crate::pressure::{boundary_values_pbc, closed_spaces, divergence, level_cells, pressure_bc_with, PressureBc};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_linalg::SolveControl;
use rcfd_mesh::overlap::{nearest_faces, Fault, Gap, GapSpec, Overlap, Spaces};
use rcfd_mesh::{Mesh, PatchKind};
use std::sync::Arc;

mod sides;
use sides::Sides;

/// Part of the whole volume by which the space of the two meshes may differ (ADR 1673).
pub const SPACE_TOLERANCE: f64 = 1e-6;
/// Largest difference that a change may allow: a round wall of 41 flat faces lacks `(2 pi/41)^2/6` of its volume (amendment 2).
pub const LARGEST_WALL_DIFFERENCE: f64 = 4e-3;
/// Mass balance that a new flux must meet, over its largest face value (ADR 1673, V7).
const BALANCE: f64 = 1e-10;

/// Two meshes of the same space and what is needed to carry a state from one to the other.
#[derive(Debug, Clone)]
pub struct MeshChange {
    /// The mesh that is left.
    pub old: Arc<FvGeometry>,
    /// The mesh that takes over.
    pub new: Arc<FvGeometry>,
    /// The common volumes of their cells.
    pub overlap: Overlap,
    /// Per patch, of every new face the nearest old face (places in the patch).
    faces: Vec<Vec<usize>>,
    /// With an allowed difference of the walls: how the carried state is evened out.
    even: Option<Even>,
    /// The gap that shuts or opens (amendment 5).
    gap: Option<Gap>,
    /// With a gap or several spaces: which space every volume comes from and goes to.
    sides: Option<Sides>,
}

/// Evening out where the walls of the two meshes differ (ADR 1673, amendment 2).
#[derive(Debug, Clone)]
struct Even {
    /// Carried density of a field that is 1 everywhere.
    share: Vec<f64>,
    /// New cells that nothing fills, each with the neighbour whose state it takes.
    empty: Vec<(usize, usize)>,
}

impl Even {
    fn new(old: &FvGeometry, new: &FvGeometry, overlap: &Overlap) -> Result<Even> {
        let n = old.n_cells();
        let share = overlap.carry(&old.mesh, &new.mesh, &vec![1.0; n], &vec![[0.0; 3]; n]);
        let mut done: Vec<bool> = share.iter().map(|&s| s > 0.0).collect();
        let mut empty = Vec::new();
        while done.contains(&false) {
            let next: Vec<(usize, usize)> = (0..done.len())
                .filter(|&c| !done[c])
                .filter_map(|c| {
                    let near = new.mesh.cell_neighbours(c).into_iter().find(|&d| done[d]);
                    near.map(|d| (c, d))
                })
                .collect();
            if next.is_empty() {
                return Err(Error::Mesh(
                    "a part of the new mesh has nothing in common with the old one".into(),
                ));
            }
            for &(c, _) in &next {
                done[c] = true;
            }
            empty.extend(next);
        }
        Ok(Even { share, empty })
    }

    /// The mean of every new cell over its filled part.
    fn mean(&self, q: &mut [f64]) {
        for (q, s) in q.iter_mut().zip(&self.share) {
            if *s > 0.0 {
                *q /= s;
            }
        }
        for &(c, d) in &self.empty {
            q[c] = q[d];
        }
    }
}

/// What a change of mesh did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Changed {
    /// What is left of the mass balance of the new flux over its largest face value.
    pub left: f64,
    /// `V_old/V_new - 1`, the step that a uniform density takes.
    pub volume_step: f64,
    /// Relative step of the mean absolute pressure; 0 in the incompressible solver.
    pub pressure_step: f64,
}

impl MeshChange {
    /// Compares the two meshes. Refused: patches that differ in name, kind or order, periodic patches, and meshes that do not
    /// fill the same space to [`SPACE_TOLERANCE`].
    pub fn new(old: Arc<FvGeometry>, new: Arc<FvGeometry>) -> Result<MeshChange> {
        Self::with_wall_difference(old, new, SPACE_TOLERANCE)
    }

    /// [`Self::new`] for round walls whose points differ: the volumes may differ by `allowed` of the whole, up to
    /// [`LARGEST_WALL_DIFFERENCE`], where the chords of the wall faces explain it ([`Overlap::check_round`]).
    pub fn with_wall_difference(old: Arc<FvGeometry>, new: Arc<FvGeometry>, allowed: f64) -> Result<MeshChange> {
        Self::with_gap(old, new, allowed, None).map_err(|(_, e)| e)
    }

    /// [`Self::with_wall_difference`] for two meshes of which one leaves out the gap `gap` between two walls (amendment 5):
    /// what the gap holds stays on the side of its mouth. The error says what in the description of the gap it disagrees with.
    pub fn with_gap(
        old: Arc<FvGeometry>,
        new: Arc<FvGeometry>,
        allowed: f64,
        gap: Option<&GapSpec>,
    ) -> std::result::Result<MeshChange, (Fault, Error)> {
        let of_mesh = |e: Error| (Fault::Mesh, e);
        let overlap = Self::compare(&old, &new, allowed).map_err(of_mesh)?;
        let round = allowed > SPACE_TOLERANCE;
        let mut overlap = overlap;
        let gap = match gap {
            Some(spec) => {
                let allowed = round.then_some(allowed);
                Some(Gap::find(&mut overlap, &old.mesh, &new.mesh, spec, allowed)?)
            }
            None => {
                let fits = if round {
                    overlap.check_round(&old.mesh, &new.mesh, allowed)
                } else {
                    overlap.check(SPACE_TOLERANCE)
                };
                fits.map_err(of_mesh)?;
                None
            }
        };
        let (a, b) = (Spaces::new(&old.mesh), Spaces::new(&new.mesh));
        if gap.is_none() && a.count() != b.count() {
            return Err((
                Fault::Mesh,
                Error::Mesh(format!(
                    "the new mesh has {} separate spaces and the old one {}: a gap that shuts or opens is declared by closes or opens",
                    b.count(),
                    a.count()
                )),
            ));
        }
        let even = if round {
            Some(Even::new(&old, &new, &overlap).map_err(of_mesh)?)
        } else {
            None
        };
        let sides =
            (gap.is_some() || a.count() > 1).then(|| Sides::new(&old.mesh, &new.mesh, a, b, &overlap, gap.as_ref()));
        let faces = (old.mesh.patches().iter())
            .map(|p| {
                if p.size == 0 {
                    // nothing was given for single faces of a wall without faces
                    return Ok(vec![0; new.mesh.patch(&p.name).map_or(0, |q| q.size)]);
                }
                nearest_faces(&old.mesh, &new.mesh, &p.name)
            })
            .collect::<Result<Vec<_>>>()
            .map_err(of_mesh)?;
        Ok(MeshChange {
            old,
            new,
            overlap,
            faces,
            even,
            gap,
            sides,
        })
    }

    /// The common volumes of two meshes whose patches agree.
    fn compare(old: &FvGeometry, new: &FvGeometry, allowed: f64) -> Result<Overlap> {
        if !(0.0..=LARGEST_WALL_DIFFERENCE).contains(&allowed) {
            return Err(Error::InvalidValue {
                path: "dynamic_mesh.wall_difference".into(),
                reason: format!(
                    "{allowed} of the volume is outside 0 to {LARGEST_WALL_DIFFERENCE}, which a round wall of 41 faces needs"
                ),
            });
        }
        let (a, b) = (old.mesh.patches(), new.mesh.patches());
        if a.len() != b.len() || a.iter().zip(b).any(|(x, y)| x.name != y.name || x.kind != y.kind) {
            let names = |p: &[rcfd_mesh::mesh::Patch]| {
                p.iter()
                    .map(|p| format!("{} ({:?})", p.name, p.kind))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            return Err(Error::Mesh(format!(
                "the new mesh must have the patches of the old one, in the same order: {} against {}",
                names(b),
                names(a)
            )));
        }
        if let Some(p) = a
            .iter()
            .find(|p| p.kind == PatchKind::Cyclic || p.periodic_with.is_some())
        {
            return Err(Error::Mesh(format!(
                "patch {} is periodic: a run with periodic patches cannot change its mesh",
                p.name
            )));
        }
        Overlap::between(&old.mesh, &new.mesh)
    }

    /// The gap that shuts or opens.
    pub fn gap(&self) -> Option<&Gap> {
        self.gap.as_ref()
    }

    /// `V_old/V_new - 1`: the relative step of a uniform density in a closed space.
    pub fn volume_step(&self) -> f64 {
        self.old.mesh.total_volume() / self.new.mesh.total_volume() - 1.0
    }

    /// Per patch, of every new face the nearest old face (places in the patch), for `on_mesh` of a field.
    pub fn faces(&self) -> &[Vec<usize>] {
        &self.faces
    }

    /// Least-squares gradients of `q`, each scaled down so that no part of its cell gets a value outside the range of the cell,
    /// the cells that share a point with it and its boundary faces (`bvals`, index `f - n_internal`).
    pub fn limited_gradient(&self, q: &[f64], bvals: &[f64]) -> Vec<Vec3> {
        let g = &self.old;
        let mesh = &g.mesh;
        let mut point = vec![(f64::INFINITY, f64::NEG_INFINITY); mesh.n_points()];
        let widen = |r: &mut (f64, f64), v: f64| *r = (r.0.min(v), r.1.max(v));
        for f in 0..mesh.n_faces() {
            for &p in mesh.face_points(f) {
                widen(&mut point[p], q[mesh.owner()[f]]);
                if f < g.n_internal {
                    widen(&mut point[p], q[mesh.neighbour()[f]]);
                }
            }
        }
        let mut range: Vec<(f64, f64)> = q.iter().map(|&v| (v, v)).collect();
        for (c, r) in range.iter_mut().enumerate() {
            for &f in mesh.cell_faces(c) {
                for &p in mesh.face_points(f) {
                    widen(r, point[p].0);
                    widen(r, point[p].1);
                }
                if f >= g.n_internal && !g.empty[f] {
                    widen(r, bvals[f - g.n_internal]);
                }
            }
        }
        let mut grad = least_squares(g, q, bvals);
        let mut factor = vec![1.0f64; q.len()];
        for p in self.overlap.parts.iter().flatten() {
            let o = p.old;
            let d = vec3::dot(grad[o], vec3::sub(p.centre, self.overlap.centre[o]));
            let room = if d > 0.0 { range[o].1 - q[o] } else { range[o].0 - q[o] };
            if d != 0.0 {
                factor[o] = factor[o].min((room / d).max(0.0));
            }
        }
        for (g, l) in grad.iter_mut().zip(&factor) {
            *g = vec3::scale(*g, *l);
        }
        grad
    }

    /// A cell density (per volume) on the new mesh, with limited gradients; its total is kept to rounding.
    pub fn carry(&self, q: &[f64], bvals: &[f64]) -> Vec<f64> {
        self.carry_with(q, bvals, false)
    }

    /// As [`Self::carry`], for a positive density that differs by orders of magnitude between cells (`rho omega`, F-1585, ADR
    /// 1774): where the walls differ, what is lacking of the total is made up in proportion to the value of every cell. Spread
    /// evenly, a small part of the wall cells' share would be a multiple of the value far from the walls.
    pub fn carry_in_proportion(&self, q: &[f64], bvals: &[f64]) -> Vec<f64> {
        self.carry_with(q, bvals, true)
    }

    fn carry_with(&self, q: &[f64], bvals: &[f64], in_proportion: bool) -> Vec<f64> {
        let mut r = self.filled(q, bvals);
        if let Some(sides) = &self.sides {
            if self.even.is_some() {
                sides.even_out(q, &mut r, in_proportion);
            }
            self.hand_over(q, &mut r);
        } else if self.even.is_some() {
            let (old, new) = (&self.old.mesh, &self.new.mesh);
            let total = |q: &[f64], m: &Mesh| q.iter().zip(m.cell_volumes()).map(|(q, v)| q * v).sum::<f64>();
            let step = old.total_volume() / new.total_volume();
            r.iter_mut().for_each(|x| *x *= step);
            if in_proportion {
                let factor = total(q, old) / total(&r, new);
                r.iter_mut().for_each(|x| *x *= factor);
            } else {
                let lacking = (total(q, old) - total(&r, new)) / new.total_volume();
                r.iter_mut().for_each(|x| *x += lacking);
            }
        }
        r
    }

    /// As [`Self::carry`], for a quantity that is not conserved: where the walls differ nothing makes up for the volume.
    pub fn carry_mean(&self, q: &[f64], bvals: &[f64]) -> Vec<f64> {
        let mut r = self.filled(q, bvals);
        if self.gap.as_ref().is_some_and(|g| g.opens) {
            self.hand_over(q, &mut r);
            // a mean is not thinned by the volume that opens
            if let Some(gap) = &self.gap {
                sides::undo_thinning(gap, self.new.mesh.cell_volumes(), &mut r);
            }
        }
        r
    }

    /// The old state in the part of every new cell that the old mesh fills.
    fn filled(&self, q: &[f64], bvals: &[f64]) -> Vec<f64> {
        let grad = self.limited_gradient(q, bvals);
        let mut r = self.overlap.carry(&self.old.mesh, &self.new.mesh, q, &grad);
        if let Some(even) = &self.even {
            even.mean(&mut r);
        } else if let Some(gap) = self.gap.as_ref().filter(|g| g.opens) {
            sides::of_filled_part(gap, self.new.mesh.cell_volumes(), &mut r);
        }
        r
    }

    /// What the gap holds goes to the cells next to its mouths, or comes from them.
    fn hand_over(&self, q: &[f64], r: &mut [f64]) {
        if let Some(gap) = &self.gap {
            sides::hand_over(gap, self.new.mesh.cell_volumes(), q, r);
        }
    }

    /// As [`Self::carry`], for a vector.
    pub fn carry_vector(&self, q: &[Vec3], bvals: &[Vec3]) -> Vec<Vec3> {
        let part = |k: usize| {
            let of = |v: &[Vec3]| v.iter().map(|x| x[k]).collect::<Vec<_>>();
            self.carry(&of(q), &of(bvals))
        };
        let [x, y, z] = [0, 1, 2].map(part);
        (0..x.len()).map(|c| [x[c], y[c], z[c]]).collect()
    }

    /// A cell total (not a density) on the new mesh, spread evenly in every old cell.
    pub fn carry_total(&self, total: &[f64]) -> Vec<f64> {
        let q: Vec<f64> = total
            .iter()
            .zip(self.old.mesh.cell_volumes())
            .map(|(t, v)| t / v)
            .collect();
        let flat = vec![[0.0; 3]; q.len()];
        let mut density = self.overlap.carry(&self.old.mesh, &self.new.mesh, &q, &flat);
        if let Some(gap) = &self.gap {
            if gap.opens {
                sides::of_filled_part(gap, self.new.mesh.cell_volumes(), &mut density);
            }
            self.hand_over(&q, &mut density);
        }
        density
            .iter()
            .zip(self.new.mesh.cell_volumes())
            .map(|(d, v)| d * v)
            .collect()
    }
}

/// Corrects the face flux `phi` so that the flux out of every cell is `rate`: `phi -= |S|/d (psi_n - psi_c)`, where `psi` is
/// zero on faces with given pressure and has no gradient on the others. Without a given pressure anywhere `rate` is shifted
/// evenly to what goes through the boundary, in every separate space for itself. Returns the largest departure left over the largest flux; one above `1e-10` is an
/// error.
pub fn balance_flux(geom: &FvGeometry, pbc: &PressureBc, phi: &mut [f64], mut rate: Vec<f64>) -> Result<f64> {
    let (mesh, ni) = (&geom.mesh, geom.n_internal);
    if pbc.coupled.iter().any(|c| c.is_some()) {
        return Err(Error::Numerical(
            "balance_flux: periodic faces are not supported".into(),
        ));
    }
    let coeffs: Vec<FaceCoeffs> = pbc
        .coeffs
        .iter()
        .zip(&geom.dn)
        .map(|(c, dn)| {
            if c.c != 0.0 {
                FaceCoeffs::from_value(0.0, 0.0, *dn)
            } else {
                FaceCoeffs {
                    a: 1.0,
                    b: 0.0,
                    c: 0.0,
                    d: 0.0,
                }
            }
        })
        .collect();
    let space_of = |c: usize| geom.spaces.as_ref().map_or(0, |s| s.of[c]);
    for (s, _) in closed_spaces(geom, pbc)
        .iter()
        .enumerate()
        .filter(|(_, closed)| **closed)
    {
        let outer = (ni..mesh.n_faces()).filter(|&f| !geom.empty[f] && space_of(mesh.owner()[f]) == s);
        let out: f64 = outer.map(|f| phi[f]).sum();
        let all = || (0..rate.len()).filter(|&c| space_of(c) == s);
        let volume = match &geom.spaces {
            Some(_) => all().map(|c| mesh.cell_volumes()[c]).sum(),
            None => mesh.total_volume(),
        };
        let shift = (out - all().map(|c| rate[c]).sum::<f64>()) / volume;
        for (c, (r, v)) in rate.iter_mut().zip(mesh.cell_volumes()).enumerate() {
            if space_of(c) == s {
                *r += shift * v;
            }
        }
    }
    let mut m = laplacian(geom, &vec![1.0; mesh.n_faces()], &coeffs, None);
    for c in level_cells(geom, pbc, 0) {
        m.a.diag[c] *= 2.0;
    }
    let ctl = SolveControl {
        tol_abs: 0.0,
        tol_rel: 1e-6,
        max_iter: 20_000,
    };
    let mut left = f64::INFINITY;
    // each sweep solves for what the last one left, which rounding cannot stall
    for _ in 0..8 {
        m.b = rate.iter().zip(divergence(geom, phi)).map(|(r, d)| r - d).collect();
        let scale = phi.iter().chain(&rate).fold(0.0f64, |a, x| a.max(x.abs()));
        let now = m.b.iter().fold(0.0f64, |a, x| a.max(x.abs())) / scale.max(1e-300);
        if !now.is_finite() {
            return Err(Error::Numerical(
                "the face flux after the change of mesh is not a number".into(),
            ));
        }
        // at rounding, or no longer getting better
        if now <= 1e-14 || (now <= BALANCE && now > 0.1 * left) {
            left = now;
            break;
        }
        left = now;
        let mut psi = vec![0.0; geom.n_cells()];
        if m.a.is_symmetric() && geom.n_cells() > 2000 {
            m.solve_amg(&mut psi, &ctl);
        } else {
            m.solve(&mut psi, &ctl);
        }
        for f in 0..mesh.n_faces() {
            let o = mesh.owner()[f];
            if f < ni {
                phi[f] -= geom.lap_coeff[f] * (psi[mesh.neighbour()[f]] - psi[o]);
            } else if !geom.empty[f] {
                phi[f] -= mesh.face_area(f) * coeffs[f - ni].gradient(psi[o]);
            }
        }
    }
    let end: Vec<f64> = rate.iter().zip(divergence(geom, phi)).map(|(r, d)| r - d).collect();
    let scale = phi.iter().chain(&rate).fold(0.0f64, |a, x| a.max(x.abs()));
    left = left.min(end.iter().fold(0.0f64, |a, x| a.max(x.abs())) / scale.max(1e-300));
    if left > BALANCE {
        return Err(Error::Numerical(format!(
            "the face flux after the change of mesh does not fit the mass balance: {left:.2e} of the largest flux is left"
        )));
    }
    Ok(left)
}

impl PimpleSolver {
    /// Changes to the mesh of `change` between two steps (F-1509, ADR 1673): the momentum is carried by the common volumes, the
    /// pressure as a volume mean, and the flux is made divergence-free. What [`Self::replace_mesh`] refuses is refused here; the
    /// solver is then unchanged.
    pub fn change_mesh(&mut self, change: &MeshChange) -> Result<Changed> {
        let (old, new) = (&self.geom, change.new.clone());
        if !Arc::ptr_eq(old, &change.old) {
            return Err(Error::Numerical(
                "change_mesh: the change was made for another mesh than that of the solver".into(),
            ));
        }
        let pbc = pressure_bc_with(old, &self.u, &self.p, true);
        let pb = boundary_values_pbc(old, &pbc, &self.p.values);
        let u = change.carry_vector(&self.u.values, &self.u.boundary_values(old));
        let p = change.carry_mean(&self.p.values, &pb);
        let u_field = self.u.on_mesh(u.clone(), change.faces());
        let p_field = self.p.on_mesh(p.clone(), change.faces());
        let mut phi = face_flux(&new, &u, &u_field.boundary_values(&new));
        let pbc = pressure_bc_with(&new, &u_field, &p_field, true);
        let left = balance_flux(&new, &pbc, &mut phi, vec![0.0; new.n_cells()])?;
        let cell = change.overlap.heir(self.settings.p_ref.0).unwrap_or(0);
        self.replace_mesh(new, u, p, phi).map_err(Error::Numerical)?;
        self.u = u_field;
        self.p = p_field;
        self.settings.p_ref.0 = cell;
        Ok(Changed {
            left,
            volume_step: change.volume_step(),
            pressure_step: 0.0,
        })
    }
}
