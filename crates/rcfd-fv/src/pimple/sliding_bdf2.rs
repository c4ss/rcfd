//! BDF2 on a sliding mesh (F-1047, ADR 1286).
//!
//! With `r = dt/dt_old`, `c0 = (1+2r)/(1+r)`, `c1 = 1+r`, `c2 = r^2/(1+r)` a step solves
//!
//! ```text
//! (c0 V1 u1 - c1 V0 u0 + c2 V00 u00)/dt + sum_f (phi - m3)_f u_f - diffusion = -V1 grad p,   sum_f phi_f = 0
//! ```
//!
//! where `m3` is the three-level mesh flux, `c0 m1 - (c2/r) m0` on the faces both steps have and closed on the interface faces
//! against `(c0 V1 - c1 V0 + c2 V00)/dt`. [`SlidingHistory`] keeps, beside the mesh pair, what a step needs of the one before; it
//! turns the data of `sliding::sliding_step` or `sliding_periodic::periodic_sliding_step` into the three-level data:
//!
//! ```text
//! let mut st = sliding_step(&s.geom, &cur, &new, &s.phi, &s.u.values, dt)?;
//! let older = history.annulus(&s, &cur, &new, &mut st, PartCoupling::LargestTarget, dt)?;
//! let mut dpdn = rotor_wall_conditions(&mut s.u, &st, &g, &new, walls, omega, dt)?;
//! if let Some(o) = &older { o.wall_gradients(&s.u, &st.geom, walls, &mut dpdn)?; }
//! s.step_sliding_bdf2(dt, st, older, dpdn)?;
//! history.accept();
//! ```
//!
//! A step without the step before (`None`) is the implicit Euler step.

use super::{PimpleSolver, StepInfo};
use crate::field::VectorField;
use crate::geometry::FvGeometry;
use crate::motion_mesh::restart::{array, find};
use crate::sliding::{self, PartCoupling, SlidingStep};
use crate::sliding_defect::InterfaceDefect;
use crate::sliding_periodic::{self, PeriodicSlidingStep, Reimage};
use rcfd_core::vec3::{self, Vec3};
use rcfd_mesh::motion::mat_vec;
use rcfd_mesh::sliding::SlidingMesh;
use rcfd_mesh::sliding_periodic::PeriodicSlidingMesh;

/// The BDF2 weights `(c0, c1, c2)` for the step ratio `r`.
pub(crate) fn weights(r: f64) -> (f64, f64, f64) {
    ((1.0 + 2.0 * r) / (1.0 + r), 1.0 + r, r * r / (1.0 + r))
}

/// One step as the next one needs it. Face data are on the mesh of its end.
struct Level {
    /// The solver's step count at its end.
    step_no: usize,
    dt: f64,
    /// Cell volumes at its start.
    vol: Vec<f64>,
    /// Its two-level mesh flux.
    mesh_flux: Vec<f64>,
    /// The Rhie-Chow defect of its start, zero on the interface faces.
    defect: Vec<f64>,
    /// The boundary velocity of its start, a rotor's in the image of its end.
    wall: Vec<Vec3>,
    /// The carried defect of its start on every interface face, wrap pairs too; empty without the opt-in of ADR 1340.
    interface: Vec<f64>,
}

/// The step before, for the next BDF2 step of a sliding pair. A step's own level is pending until [`Self::accept`], so a step
/// may be built and taken again from the same start.
#[derive(Default)]
pub struct SlidingHistory {
    last: Option<Level>,
    pending: Option<Level>,
}

/// The oldest level of a BDF2 step, on the mesh of its end.
#[derive(Debug, Clone)]
pub struct OlderLevel {
    /// Size of the step before.
    pub dt_old: f64,
    /// Cell volumes at level `n-1`.
    pub vol: Vec<f64>,
    /// Face flux at level `n-1`, without divergence.
    pub phi: Vec<f64>,
    /// Rhie-Chow defect of level `n-1` on the internal faces, zero on the interface faces.
    pub defect: Vec<f64>,
    /// Boundary velocity at the levels `n` and `n-1`, a rotor's in the image of the end of the step.
    walls: [Vec<Vec3>; 2],
    dt: f64,
}

impl OlderLevel {
    /// The three-level pressure gradient `-n . (c0 u_b1 - c1 u_b0 + c2 u_b00)/dt` of the listed walls in `dpdn`, the new wall
    /// velocity `u_b1` read from `u`.
    pub fn wall_gradients(
        &self,
        u: &VectorField,
        g: &FvGeometry,
        patches: &[String],
        dpdn: &mut [f64],
    ) -> Result<(), String> {
        let (c0, c1, c2) = weights(self.dt / self.dt_old);
        let ni = g.n_internal;
        let new = u.boundary_values(g);
        for name in patches {
            let patch = g
                .mesh
                .patch(name)
                .ok_or_else(|| format!("three-level wall gradients: no patch '{name}'"))?;
            for f in patch.faces() {
                let i = f - ni;
                if i >= dpdn.len() || i >= self.walls[0].len() || i >= self.walls[1].len() {
                    return Err(format!("three-level wall gradients: '{name}' is not on every mesh"));
                }
                let (b0, b00) = (self.walls[0][i], self.walls[1][i]);
                let a = [0, 1, 2].map(|k| (c0 * new[i][k] - c1 * b0[k] + c2 * b00[k]) / self.dt);
                dpdn[i] = -vec3::dot(vec3::unit(g.mesh.face_area_vectors()[f]), a);
            }
        }
        Ok(())
    }
}

/// The parts of a step's data, of either pair, that the three-level data are made from.
struct Parts<'a> {
    mesh_flux: &'a mut Vec<f64>,
    vol_old: &'a [f64],
    old_defect: &'a [f64],
    reimage: Option<&'a Reimage>,
}

impl SlidingHistory {
    /// An empty history: the next step is an Euler step.
    pub fn new() -> Self {
        Self::default()
    }

    /// The step built last was taken.
    pub fn accept(&mut self) {
        if self.pending.is_some() {
            self.last = self.pending.take();
        }
    }

    /// The step before as named arrays for a restart file (F-1452, ADR 1591); nothing without one.
    pub(crate) fn put_state(&self, out: &mut Vec<(String, Vec<f64>)>) {
        let Some(l) = &self.last else { return };
        for (name, v) in [
            ("step", vec![l.step_no as f64, l.dt]),
            ("vol", l.vol.clone()),
            ("mesh_flux", l.mesh_flux.clone()),
            ("defect", l.defect.clone()),
            ("wall", l.wall.iter().flatten().copied().collect()),
            ("interface", l.interface.clone()),
        ] {
            out.push((format!("last.{name}"), v));
        }
    }

    /// The history of the arrays of [`put_state`](Self::put_state) on the mesh of `g`, whose interface has `listed` faces and wrap
    /// pairs; empty when the state is of an Euler run or of another step than `step_no`, as a step would take it.
    pub(crate) fn from_state(
        state: &[(String, Vec<f64>)],
        g: &FvGeometry,
        listed: usize,
        step_no: usize,
    ) -> Result<Self, String> {
        if !state.iter().any(|x| x.0.starts_with("last.")) {
            return Ok(Self::new());
        }
        let get = |name: &str, len: usize| array(state, &format!("last.{name}"), len);
        let step = get("step", 2)?;
        // the wall values lie on the mesh of the step's start, whose wrap patches, the last ones, may have another size
        let wall = find(state, "last.wall").ok_or("the state of the sliding mesh has no 'last.wall'")?;
        let fixed: usize = (g.mesh.patches().iter())
            .filter(|p| !sliding_periodic::PeriodicSlidingStep::wrap_patches().contains(&p.name.as_str()))
            .map(|p| p.size)
            .sum();
        if wall.len() % 3 != 0 || wall.len() < 3 * fixed {
            return Err(format!(
                "the sliding mesh's 'last.wall' has {} values, not {} or more",
                wall.len(),
                3 * fixed
            ));
        }
        let level = Level {
            step_no: step[0] as usize,
            dt: step[1],
            vol: get("vol", g.n_cells())?.to_vec(),
            mesh_flux: get("mesh_flux", g.mesh.n_faces())?.to_vec(),
            defect: get("defect", g.n_internal)?.to_vec(),
            wall: wall.chunks_exact(3).map(|v| [v[0], v[1], v[2]]).collect(),
            interface: match find(state, "last.interface") {
                Some([]) => Vec::new(),
                _ => get("interface", listed)?.to_vec(),
            },
        };
        Ok(SlidingHistory {
            last: Some(level).filter(|l| l.step_no == step_no),
            pending: None,
        })
    }

    /// Keeps the oldest flux and its defect on every face of a step whose data kept theirs
    /// ([`SlidingStep::keep_interface_flux`], called before [`Self::annulus`] or [`Self::sector`]; ADR 1292 D4). The defect of
    /// an interface face is the one the step before had, zero after a step that turned.
    pub fn keep_interface_flux(&self, s: &PimpleSolver, older: &mut OlderLevel) {
        if let (Some(l), Some(phi)) = (&self.last, &s.phi_hist.older) {
            if phi.len() == older.phi.len() && l.defect.len() == older.defect.len() {
                older.phi.clone_from(phi);
                older.defect.clone_from(&l.defect);
            }
        }
    }

    /// Carries the interface defect of the oldest level to the faces of the step (F-1258, ADR 1340 D6). Call it after
    /// [`Self::annulus`] or [`Self::sector`], which began the step; `carried` are the defects of its old level on all its interface
    /// faces, kept for the next step. `kept`: the step kept its interface faces, and so the oldest level has its defect.
    pub fn carry_defect(
        &mut self,
        by: &InterfaceDefect,
        carried: Vec<f64>,
        kept: bool,
        older: Option<&mut OlderLevel>,
    ) {
        if let (false, Some(l), Some(o)) = (kept, &self.last, older) {
            if let Some(d) = by.carry(&l.interface) {
                by.put(&d, &mut o.defect);
            }
        }
        if let Some(l) = &mut self.pending {
            l.interface = carried;
        }
    }

    /// Makes `step`, the data of the step of size `dt` from `old` (the mesh `s` holds) to `new`, three-level: its mesh flux
    /// becomes `m3` and the oldest level is returned. `None`, and `step` unchanged, when the step before is not known. Call it
    /// before the wall conditions of the step are set, with the coupling rule `step` was built with.
    pub fn annulus(
        &mut self,
        s: &PimpleSolver,
        old: &SlidingMesh,
        new: &SlidingMesh,
        step: &mut SlidingStep,
        coupling: PartCoupling,
        dt: f64,
    ) -> Result<Option<OlderLevel>, String> {
        let map = new.face_map_from(old).map_err(|e| e.to_string())?;
        let g = step.geom.clone();
        let parts = Parts {
            mesh_flux: &mut step.mesh_flux,
            vol_old: &step.vol_old,
            old_defect: &step.old_defect,
            reimage: None,
        };
        self.build(
            s,
            &g,
            &map,
            parts,
            dt,
            |m, rate, size| sliding::close_mesh_flux(&g.mesh, new, m, rate, |c| size[c], coupling),
            |phi, u| sliding::remap_flux(&g, new, &s.geom, &map, phi, u, coupling).map(|x| x.0),
        )
    }

    /// [`Self::annulus`] for a pair with periodic seams, over a re-imaging step too.
    pub fn sector(
        &mut self,
        s: &PimpleSolver,
        old: &PeriodicSlidingMesh,
        new: &PeriodicSlidingMesh,
        step: &mut PeriodicSlidingStep,
        coupling: PartCoupling,
        dt: f64,
    ) -> Result<Option<OlderLevel>, String> {
        let map = new.face_map_from(old).map_err(|e| e.to_string())?;
        let graph = sliding_periodic::Graph::of(new);
        let g = step.geom.clone();
        let reimage = step.reimage;
        let parts = Parts {
            mesh_flux: &mut step.mesh_flux,
            vol_old: &step.vol_old,
            old_defect: &step.old_defect,
            reimage: reimage.as_ref(),
        };
        self.build(
            s,
            &g,
            &map,
            parts,
            dt,
            |m, rate, size| sliding_periodic::close_mesh_flux(&g, new, &graph, m, rate, |c| size[c], coupling),
            |phi, u| {
                sliding_periodic::remap_flux(&g, new, &graph, &s.geom, &map, phi, u, reimage.as_ref(), coupling)
                    .map(|x| x.0)
            },
        )
    }

    /// `close(m, rate, size)` closes a mesh flux on the interface, `remap(phi, u)` projects an old flux.
    #[allow(clippy::too_many_arguments)]
    fn build(
        &mut self,
        s: &PimpleSolver,
        g: &FvGeometry,
        map: &[Option<usize>],
        p: Parts,
        dt: f64,
        close: impl Fn(&mut [f64], Vec<f64>, &[f64]) -> Result<(), String>,
        remap: impl Fn(&[f64], &[Vec3]) -> Result<Vec<f64>, String>,
    ) -> Result<Option<OlderLevel>, String> {
        let own = s.geom.mesh.owner();
        let turned = |mut v: Vec<Vec3>| {
            if let Some(ri) = p.reimage {
                for (i, x) in v.iter_mut().enumerate() {
                    // the values of the level before last may have more wrap faces, last and not read (ADR 1398 D6)
                    if own.get(s.geom.n_internal + i).is_some_and(|&c| c < ri.n_rotor_cells) {
                        *x = mat_vec(&ri.rotation, *x);
                    }
                }
            }
            v
        };
        let wall = turned(s.u.boundary_values(&s.geom));
        self.pending = Some(Level {
            step_no: s.step_no + 1,
            dt,
            vol: p.vol_old.to_vec(),
            mesh_flux: p.mesh_flux.clone(),
            defect: p.old_defect.to_vec(),
            wall: wall.clone(),
            interface: Vec::new(),
        });
        let faces = s.geom.mesh.n_faces();
        let (Some(l), Some(phi), [Some(ux), Some(uy), Some(uz)]) = (
            self.last
                .as_ref()
                .filter(|l| l.step_no == s.step_no && l.mesh_flux.len() == faces && l.vol.len() == p.vol_old.len()),
            s.phi_hist.older.as_ref().filter(|x| x.len() == faces),
            [0, 1, 2].map(|k| s.hist_u[k].older.as_ref()),
        ) else {
            return Ok(None);
        };
        let r = dt / l.dt;
        let (c0, c1, c2) = weights(r);
        // D1: the mapped faces, then the closure on the interface
        for (m, g0) in p.mesh_flux.iter_mut().zip(map) {
            if let Some(g0) = g0 {
                *m = c0 * *m - c2 / r * l.mesh_flux[*g0];
            }
        }
        let (v1, v0, v00) = (g.mesh.cell_volumes(), p.vol_old, &l.vol);
        let rate = (0..v1.len()).map(|c| (c0 * v1[c] - c1 * v0[c] + c2 * v00[c]) / dt);
        let size: Vec<f64> = (0..v1.len())
            .map(|c| (c0 * v1[c] + c1 * v0[c] + c2 * v00[c]) / dt)
            .collect();
        close(p.mesh_flux, rate.collect(), &size)?;
        // D2, D3
        let u: Vec<Vec3> = (0..ux.len()).map(|c| [ux[c], uy[c], uz[c]]).collect();
        let phi = remap(phi, &u)?;
        let defect = (0..g.n_internal)
            .map(|f| map[f].filter(|&g0| g0 < l.defect.len()).map_or(0.0, |g0| l.defect[g0]))
            .collect();
        Ok(Some(OlderLevel {
            dt_old: l.dt,
            vol: l.vol.clone(),
            phi,
            defect,
            walls: [wall, turned(l.wall.clone())],
            dt,
        }))
    }
}

impl PimpleSolver {
    /// [`step_sliding`](Self::step_sliding) with BDF2 (`settings.time_scheme`, ADR 1286): `step` and `older` from
    /// [`SlidingHistory::annulus`]; without `older` the Euler step. The refusals of `step_sliding` apply, and the
    /// fractional-step advance is refused, leaving the solver unchanged.
    pub fn step_sliding_bdf2(
        &mut self,
        dt: f64,
        step: SlidingStep,
        older: Option<OlderLevel>,
        wall_dpdn: Vec<f64>,
    ) -> Result<StepInfo, String> {
        self.sliding_advance(
            "step_sliding_bdf2",
            dt,
            step.geom,
            step.mesh_flux,
            step.vol_old,
            step.phi_old,
            step.old_defect,
            wall_dpdn,
            &[],
            None,
            Some(older),
        )
    }

    /// [`step_sliding_periodic`](Self::step_sliding_periodic) with BDF2, as [`step_sliding_bdf2`](Self::step_sliding_bdf2);
    /// `step` and `older` from [`SlidingHistory::sector`].
    pub fn step_sliding_periodic_bdf2(
        &mut self,
        dt: f64,
        step: PeriodicSlidingStep,
        older: Option<OlderLevel>,
        wall_dpdn: Vec<f64>,
    ) -> Result<StepInfo, String> {
        self.sliding_advance(
            "step_sliding_periodic_bdf2",
            dt,
            step.geom,
            step.mesh_flux,
            step.vol_old,
            step.phi_old,
            step.old_defect,
            wall_dpdn,
            &PeriodicSlidingStep::wrap_patches(),
            step.reimage.as_ref(),
            Some(older),
        )
    }
}
