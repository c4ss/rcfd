//! k-omega SST on the sliding rotor-stator mesh (F-1046, ADR 1273 D2 to D4, D8) and on a moving or deforming mesh (F-1048,
//! ADR 1295).
//!
//! At every step [`KOmegaSst::move_to`] takes the model to the new joined mesh: the cells keep their numbers, everything that
//! belongs to faces or distances is renewed. The sweeps of the step then solve, per cell,
//!
//! ```text
//! (V1 q1 - V0 q0)/dt + sum_f sigma (phi - m)_f q_f - sum_f sigma Gamma_f (grad q)_f . S_f = V0 (sources)
//! ```
//!
//! with the flux relative to the mesh given by the caller. With the geometric conservation law `V1 - V0 = dt sum_f sigma m_f`
//! the sources over the old volume `V0` are what keeps a uniform k and omega uniform and equal to the mesh at rest, while
//! every flux stays conservative. A BDF2 step (ADR 1286) has the three-level derivative with the volume of each level and the
//! sources over `(1 + r) V0 - r V00`, with a term for the curvature of q in time (ADR 1304). The two faces of a wrap pair take one diffusivity and each other's new value. The other
//! periodic pairs (the true seams of a sector) take the partner's value of the last sweep, or with the option
//! `periodic_partner` = `new_level` the new one, at rest as well (F-1252, ADR 1302).

use super::{wall_omega, KOmegaSst, SstTime};
use crate::eddy::patch_faces;
use crate::wall::{wall_distance_across, wall_distance_periodic};
use rcfd_core::Result;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::ddt::{History, TimeScheme};
use rcfd_fv::pimple::closure::SlidingMove;
use rcfd_fv::{FvGeometry, FvMatrix, PeriodicPair, ScalarField};
use rcfd_linalg::{bicgstab, CsrMatrix, Ilu0, SolveControl};
use rcfd_mesh::PatchKind;

/// What the sweeps of a sliding step need beside the model's own state.
#[derive(Clone)]
pub(super) struct SstMoving {
    /// Cell volumes of the start of the step.
    vol_old: Vec<f64>,
    /// Cell volumes of the start of the step before, on a BDF2 step (ADR 1286 D6).
    vol_older: Option<Vec<f64>>,
    /// The volumes of the source terms.
    vol_src: Vec<f64>,
    /// The pairs whose partner is taken at the new level: the wrap pairs, and the true seams with `implicit_pairs`.
    implicit: Vec<PeriodicPair>,
    /// The pairs that take one diffusivity: the wrap pairs, and the true seams when the model is set to pair them.
    pub(super) paired: Vec<PeriodicPair>,
    /// Whether a cell is one of the rotor's.
    rotor: Vec<bool>,
    /// The faces between rotor and stator cells: direct interface faces and wrap pairs.
    interface: Vec<bool>,
    /// The k flux balance of the last sweep.
    k_balance: f64,
}

/// A link of a periodic pair: row, column, coefficient.
type Link = (usize, usize, f64);

impl SstMoving {
    /// The volumes of the source terms.
    pub(super) fn source_volumes(&self) -> &[f64] {
        &self.vol_src
    }

    /// The volumes of cell `c` at the start of the step and of the step before, on a BDF2 step.
    pub(super) fn levels(&self, c: usize) -> (f64, f64) {
        (
            self.vol_old[c],
            self.vol_older.as_ref().map_or(self.vol_old[c], |v| v[c]),
        )
    }

    /// The time derivative added with the new volumes takes each old value with the volume of its level. A three-level step also
    /// gets `-r (V0 - V00)(q1 - (1 + r) q0 + r q00)/dt` as a source (F-1262, ADR 1304): what the volume of the sources, exact for
    /// a q linear in time, leaves of a uniform q. It is of second order in time for every q.
    pub(super) fn old_volumes(&self, m: &mut FvMatrix, vol: &[f64], t: &SstTime, q: &History) {
        if let (Some(v00), Some(older), Some(dt_old)) = (&self.vol_older, &q.older, q.dt_old) {
            let r = t.dt / dt_old;
            let (c1, c2) = (1.0 + r, r * r / (1.0 + r));
            for c in 0..vol.len() {
                let (d0, d00) = (self.vol_old[c] - vol[c], v00[c] - vol[c]);
                m.b[c] += (c1 * d0 * q.old[c] - c2 * d00 * older[c]) / t.dt;
                let a = r * (self.vol_old[c] - v00[c]) / t.dt;
                m.a.diag[c] += a;
                m.b[c] += a * ((1.0 + r) * q.old[c] - r * older[c]);
            }
            return;
        }
        for c in 0..vol.len() {
            m.b[c] += (self.vol_old[c] - vol[c]) / t.dt * q.old[c];
        }
    }
}

impl KOmegaSst {
    /// The distance to the nearest wall on the current mesh `g` of a sliding step: to the walls and their images one period away (ADR
    /// 1273 D3), or across any number of sides after [`KOmegaSst::set_walls_across`] (ADR 1838).
    pub fn moved_wall_distance(&self, g: &FvGeometry) -> Result<Vec<f64>> {
        let walls: Vec<&str> = self.wall_names.iter().map(String::as_str).collect();
        if self.walls_across {
            wall_distance_across(g, &walls)
        } else {
            wall_distance_periodic(g, &walls)
        }
    }

    /// Take the model to the new mesh of a sliding step (ADR 1273 D2); the sweeps until the next call are those of this step.
    /// Call it after [`KOmegaSst::begin_step`].
    pub fn move_to(&mut self, step: &SlidingMove) -> Result<()> {
        let g = step.geom.clone();
        let mesh = &g.mesh;
        let walls: Vec<&str> = self.wall_names.iter().map(String::as_str).collect();
        let wall_dist = self.moved_wall_distance(&g)?;
        let wall_faces = patch_faces(&g, &walls);
        let own = mesh.owner();
        let mut cell_wall_face = vec![usize::MAX; g.n_cells()];
        for &f in &wall_faces {
            let best = &mut cell_wall_face[own[f]];
            if *best == usize::MAX || g.dn[f - g.n_internal] < g.dn[*best - g.n_internal] {
                *best = f;
            }
        }
        // Menter's wall value where the height of the wall cells changed
        for name in &walls {
            let (Some(new), Some(old)) = (mesh.patch(name), self.geom.mesh.patch(name)) else {
                continue;
            };
            let y: Vec<f64> = new.faces().map(|f| g.dn[f - g.n_internal]).collect();
            let y0 = old.faces().map(|f| self.geom.dn[f - self.geom.n_internal]);
            if y.len() == new.size && y.iter().zip(y0).all(|(a, b)| (a - b).abs() <= 1e-12 * b) {
                continue;
            }
            let vals = y.iter().map(|&y| [wall_omega(self.nu, y), 0.0, 0.0]).collect();
            self.omega
                .set_bc(&g, name, Box::new(FixedValue(Profile::PerFace(vals))))?;
        }
        for (i, w) in self.wall_nut.iter_mut().enumerate() {
            w.0 = wall_faces[i];
        }
        let mut rotor = vec![false; g.n_cells()];
        step.rotor_cells.iter().for_each(|&c| rotor[c] = true);
        let nei = mesh.neighbour();
        let mut interface: Vec<bool> = (0..mesh.n_faces())
            .map(|f| f < g.n_internal && rotor[own[f]] != rotor[nei[f]])
            .collect();
        for p in mesh.patches() {
            if p.kind == PatchKind::Cyclic && step.wrap_patches.contains(&p.name.as_str()) {
                p.faces().for_each(|f| interface[f] = true);
            }
        }
        let pairs = g.periodic_pairs()?;
        let wrap: Vec<PeriodicPair> = pairs.iter().filter(|p| interface[p.f]).copied().collect();
        let paired = if self.seam_pairs.is_some() {
            pairs.clone()
        } else {
            wrap.clone()
        };
        let implicit = if self.implicit_pairs.is_some() {
            pairs.clone()
        } else {
            wrap
        };
        if self.implicit_pairs.is_some() {
            self.implicit_pairs = Some(pairs.clone());
        }
        if self.seam_pairs.is_some() {
            self.seam_pairs = Some(pairs);
        }
        self.wall_dist = wall_dist;
        self.wall_faces = wall_faces;
        self.cell_wall_face = cell_wall_face;
        if self.equal_walls.is_some() {
            self.equal_walls = Some(crate::corner::EqualWalls::of_wall_cells(&g, &self.wall_faces));
        }
        self.geom = g;
        // ADR 1286 D6, D7: three levels when the flow step has them, else the Euler step
        let older = step
            .vol_older
            .filter(|_| self.time.as_ref().is_some_and(|t| t.k.older.is_some()));
        if let (None, Some(t)) = (older, &mut self.time) {
            t.scheme = TimeScheme::ImplicitEuler;
        }
        let vol_src = match older {
            None => step.vol_old.to_vec(),
            Some((v00, r)) => (step.vol_old.iter().zip(v00))
                .map(|(v0, v00)| (1.0 + r) * v0 - r * v00)
                .collect(),
        };
        self.moving = Some(SstMoving {
            vol_old: step.vol_old.to_vec(),
            vol_older: older.map(|(v, _)| v.to_vec()),
            vol_src,
            implicit,
            paired,
            rotor,
            interface,
            k_balance: 0.0,
        });
        Ok(())
    }

    /// Omega on the wall faces, in their order. A step renews it only where the height of a wall cell changed, so that a restart
    /// file holds it (F-1452, ADR 1591).
    pub(super) fn omega_wall(&self) -> Vec<f64> {
        let b = self.omega.boundary_values(&self.geom);
        self.wall_faces.iter().map(|&f| b[f - self.geom.n_internal]).collect()
    }

    /// Set the values of [`KOmegaSst::omega_wall`], one per wall face.
    pub(super) fn set_omega_wall(&mut self, values: &[f64]) -> std::result::Result<(), String> {
        let g = self.geom.clone();
        let mut rest = values.iter();
        for name in &self.wall_names {
            let n = g.mesh.patch(name).map_or(0, |p| p.size);
            let v = rest.by_ref().take(n).map(|&w| [w, 0.0, 0.0]).collect();
            if n > 0 {
                self.omega
                    .set_bc(&g, name, Box::new(FixedValue(Profile::PerFace(v))))
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    /// The wall faces of the current mesh, in the order of [`KOmegaSst::y_plus`].
    pub(crate) fn wall_faces(&self) -> &[usize] {
        &self.wall_faces
    }

    /// The balance of the k flux over the sliding interface in the last sweep (ADR 1273 D8): the flux out of the rotor cells
    /// plus the one out of the stator cells through the interface faces and wrap pairs, each from its own rows, over the sum
    /// of the magnitudes. `None` before the first sliding step.
    pub fn interface_k_balance(&self) -> Option<f64> {
        self.moving.as_ref().map(|m| m.k_balance)
    }

    /// The relative tolerance of the k and omega solves (library option `linear_tolerance`, ADR 1273 D9).
    pub(crate) fn set_linear_tolerance(&mut self, value: &str) -> std::result::Result<(), String> {
        match value.parse::<f64>() {
            Ok(t) if t > 0.0 && t < 1.0 => {
                self.solver.tol_rel = t;
                self.solver.tol_abs = self.solver.tol_abs.min(1e-2 * t);
                Ok(())
            }
            _ => Err(format!("linear_tolerance = '{value}': give a number between 0 and 1")),
        }
    }

    /// Library option `periodic_partner` (F-1252, ADR 1302): with `new_level` k and omega take the partner's value of every
    /// periodic pair at the new level, on a mesh at rest and on a moving one; `lagged` (the default) takes the value of the last
    /// sweep on the true seams. During a moving step it acts from the next step on. The two fields must keep the periodic
    /// condition on the periodic patches. An error, and no change, when the pairs of the mesh do not match.
    pub(crate) fn set_periodic_partner(&mut self, value: &str) -> std::result::Result<(), String> {
        self.implicit_pairs = match value {
            "lagged" => None,
            "new_level" => Some(self.geom.periodic_pairs().map_err(|e| e.to_string())?),
            other => return Err(format!("periodic_partner = '{other}': use lagged or new_level")),
        };
        Ok(())
    }

    /// Library option `periodic_scheme` (F-1322, ADR 1394 D2): with `internal` a convection scheme of k and omega that needs a
    /// gradient takes every periodic face as an internal one, in the convection, the gradient and the non-orthogonal part of the
    /// diffusion; `central` (the default) keeps the central value there and no non-orthogonal part. Without a gradient scheme
    /// neither changes anything.
    pub(crate) fn set_periodic_scheme(&mut self, value: &str) -> std::result::Result<(), String> {
        self.coupled_scheme = match value {
            "central" => false,
            "internal" => true,
            other => return Err(format!("periodic_scheme = '{other}': use central or internal")),
        };
        Ok(())
    }

    /// The implicit couplings of `pairs` for the relative flux `phi` and the diffusivity `gamma`: what the periodic condition
    /// puts on the right side with the partner's last value.
    fn pair_links(&self, pairs: &[PeriodicPair], phi: &[f64], gamma: &[f64]) -> Vec<Link> {
        let g = &self.geom;
        let own = g.mesh.owner();
        let mut links = Vec::with_capacity(2 * pairs.len());
        for p in pairs {
            let span = g.dn[p.f - g.n_internal] + g.dn[p.g - g.n_internal];
            for (f, q) in [(p.f, p.g), (p.g, p.f)] {
                let a = phi[f].min(0.0) - gamma[f] * g.mesh.face_area(f) / span;
                links.push((own[f], own[q], a));
            }
        }
        links
    }

    /// Solve `m x = b` with the partners of the wrap pairs, and of the true seams with `periodic_partner = new_level`, at the new
    /// level; `x` enters with the values of the start of the sweep.
    /// `alone`: cells whose row is their value alone (ADR 1850), which takes no link either.
    pub(super) fn solve_paired(
        &self,
        mut m: FvMatrix,
        x: &mut [f64],
        phi: &[f64],
        gamma: &[f64],
        alone: Option<&[Option<f64>]>,
    ) {
        let pairs = self
            .moving
            .as_ref()
            .map(|v| &v.implicit)
            .or(self.implicit_pairs.as_ref());
        let mut links = pairs.map_or_else(Vec::new, |p| self.pair_links(p, phi, gamma));
        if let Some(alone) = alone {
            links.retain(|l| alone[l.0].is_none());
        }
        if links.is_empty() {
            m.solve(x, &self.solver);
            return;
        }
        let csr = m.a.to_csr();
        let mut t: Vec<Link> = (0..csr.n)
            .flat_map(|r| (csr.row_ptr[r]..csr.row_ptr[r + 1]).map(move |i| (r, i)))
            .map(|(r, i)| (r, csr.col[i], csr.val[i]))
            .collect();
        for &(r, c, a) in &links {
            m.b[r] += a * x[c];
            t.push((r, c, a));
        }
        let a = CsrMatrix::from_triplets(csr.n, t);
        let ctl: &SolveControl = &self.solver;
        bicgstab(&a, &m.b, x, &Ilu0::new(&a), ctl);
    }

    /// Record the k flux balance over the interface of the sweep that took `fld` (its start values) to `new`.
    pub(super) fn record_k_balance(&mut self, fld: &ScalarField, new: &[f64], phi: &[f64], gamma: &[f64]) {
        let Some(mv) = &self.moving else { return };
        let only = |v: &[f64]| -> Vec<f64> {
            v.iter()
                .zip(&mv.interface)
                .map(|(x, &on)| if on { *x } else { 0.0 })
                .collect()
        };
        let (phi, gamma) = (only(phi), only(gamma));
        // net outflow of every cell through the interface faces
        let mut out: Vec<f64> = self
            .transport(fld, &phi, &gamma)
            .residual(new)
            .iter()
            .map(|r| -r)
            .collect();
        // the implicit part of the wrap pairs; the true seams are not the interface, their links are zero here
        for (r, c, a) in self.pair_links(&mv.implicit, &phi, &gamma) {
            out[r] += a * (new[c] - fld.values[c]);
        }
        let side = |rotor: bool| -> f64 { out.iter().zip(&mv.rotor).filter(|x| *x.1 == rotor).map(|x| x.0).sum() };
        let scale: f64 = out.iter().map(|x| x.abs()).sum();
        let balance = (side(true) + side(false)).abs() / scale.max(1e-300);
        if let Some(mv) = &mut self.moving {
            mv.k_balance = balance;
        }
    }
}
