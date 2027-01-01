//! The pressure on a moving wall in a step of another length than the one before (F-1655, ADR 1736).
//!
//! Over an implicit Euler step of length `h2` the fluid at a moving wall takes the wall's mean speed over the step, since the
//! volume must fit the way of the wall. The scheme divides the change of that speed by `h2`, but the two mean speeds are
//! `(h1 + h2)/2` apart in time. The pressure of an accelerating wall is then `(h1 + h2)/(2 h2)` times too large. The repair brings
//! the momentum at the start of the step to the right time by a potential `q`, which leaves the velocity at its end alone:
//!
//! ```text
//! div(grad q/rho) = q/(rho c^2 h2^2) + s,   dq/dn = rho d on the moved walls,   q = 0 where the pressure is given
//! d = (w1 - w0) (h1 - h2)/(h1 + h2),  rho0 u0 -> rho0 u0 + grad q,        dp/dn -> dp/dn + rho d/h2
//! ```
//!
//! `c` is the speed of sound where the pressure moves the density, else infinite; `s` is one number for every closed space, zero in an open one.

use crate::fvmatrix::FvMatrix;
use crate::geometry::FvGeometry;
use crate::pressure::{
    boundary_values_pbc, closed_spaces, corrected_flux, face_interpolate, solve_pressure_parts_src_k, PressureBc,
    PressureControls,
};
use rcfd_core::vec3::{self, Vec3};

/// What an implicit moving step does when it is longer or shorter than the one before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnevenSteps {
    /// The step as it is: the pressure of an accelerating wall has a false part.
    #[default]
    Plain,
    /// The start of the step is brought to the right time.
    Corrected,
}

/// Difference of two step lengths, over the first, up to which they count as equal.
const EVEN: f64 = 1e-9;
/// Change of a wall flux, over the largest mesh flux, up to which the wall counts as steady.
const STEADY: f64 = 1e-9;
/// The same for [`FalsePart`], which is told to the user.
const ACCELERATED: f64 = 1e-3;
/// Smallest false part that is told to the user.
const TOLD: f64 = 0.01;

/// The first step of a run whose pressure at an accelerating wall has a false part worth telling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FalsePart {
    /// Time at the end of the step.
    pub time: f64,
    /// Length of the step before.
    pub dt_old: f64,
    /// Length of the step.
    pub dt: f64,
    /// False part of the wall's acceleration pressure, `(dt_old - dt)/(2 dt)`.
    pub part: f64,
}

/// The end of a moving step.
#[derive(Debug, Clone)]
struct End {
    time: f64,
    dt: f64,
    /// Mesh flux of the boundary faces; `None` when the mesh has changed since.
    flux: Option<Vec<f64>>,
}

/// What a solver remembers of its last moving steps.
#[derive(Debug, Clone, Default)]
pub(crate) struct StepWatch {
    pub(crate) mode: UnevenSteps,
    /// The end of the last step and that of the one before, so that a step may be taken again.
    ends: Vec<End>,
    /// The first step with a false part, until it is asked for.
    pub(crate) told: Option<FalsePart>,
    any_told: bool,
    /// The wall gradients that the last step used, when it changed them.
    pub(crate) walls: Option<Vec<f64>>,
}

/// The change `d` of the normal speed at the start of the step, per boundary face; zero off the moved walls.
pub(crate) struct Jump(Vec<f64>);

impl StepWatch {
    /// Look at the step of length `dt` from `time` onto `new`, whose boundary faces with a finite `wall_dpdn` are moved walls.
    /// The jump to take out, with `wall_dpdn` changed to fit; `None` where nothing is to be done.
    pub(crate) fn begin(
        &mut self,
        time: f64,
        dt: f64,
        new: &FvGeometry,
        mesh_flux: &[f64],
        wall_dpdn: &mut [f64],
    ) -> Option<Jump> {
        self.walls = None;
        // a step that is taken again starts from the end before the last one
        self.ends.retain(|e| e.time <= time);
        let ni = new.n_internal;
        let last = self.ends.last().filter(|e| e.time.to_bits() == time.to_bits()).cloned();
        self.ends.push(End {
            time: time + dt,
            dt,
            flux: Some(mesh_flux[ni..].to_vec()),
        });
        if self.ends.len() > 2 {
            self.ends.remove(0);
        }
        let last = last.filter(|e| (e.dt - dt).abs() > EVEN * e.dt)?;
        let sf = new.mesh.face_area_vectors();
        let old = last.flux.filter(|f| f.len() == wall_dpdn.len());
        let mut d = vec![0.0; wall_dpdn.len()];
        let mut change = 0.0f64;
        for (i, g) in wall_dpdn.iter().enumerate() {
            let area = vec3::norm(sf[ni + i]);
            if !g.is_finite() || new.empty[ni + i] || area == 0.0 {
                continue;
            }
            // `dp/dn = -n . (w1 - w0)/dt` on a mesh whose old faces are gone
            let flux = match &old {
                Some(m0) => mesh_flux[ni + i] - m0[i],
                None => -g * dt * area,
            };
            d[i] = flux / area;
            change = change.max(flux.abs());
        }
        let largest = mesh_flux.iter().fold(0.0f64, |m, f| m.max(f.abs()));
        if change <= STEADY * largest {
            return None;
        }
        if self.mode == UnevenSteps::Plain {
            let part = (last.dt - dt) / (2.0 * dt);
            if !self.any_told && part.abs() > TOLD && change > ACCELERATED * largest {
                self.any_told = true;
                self.told = Some(FalsePart {
                    time: time + dt,
                    dt_old: last.dt,
                    dt,
                    part,
                });
            }
            return None;
        }
        let share = (last.dt - dt) / (last.dt + dt);
        for (d, g) in d.iter_mut().zip(wall_dpdn.iter_mut()) {
            *d *= share;
            if g.is_finite() {
                *g += *d / dt;
            }
        }
        self.walls = Some(wall_dpdn.to_vec());
        Some(Jump(d))
    }

    /// The mesh has other faces from now on; the length of the last step stays.
    pub(crate) fn faces_changed(&mut self) {
        for e in &mut self.ends {
            e.flux = None;
        }
    }
}

/// The potential `q` of a [`Jump`]: the change of the momentum at the start of the step.
#[derive(Debug, Clone)]
pub(crate) struct Shift {
    /// `grad q` of every cell.
    cells: Vec<Vec3>,
    /// The old Rhie-Chow defect gets this at every internal face: the face gradient of `q` less the interpolated cell gradient.
    pub(crate) defect: Vec<f64>,
}

impl Shift {
    /// `b += V grad q/dt` of component `k`.
    pub(crate) fn add_to(&self, m: &mut FvMatrix, vol: &[f64], k: usize, dt: f64) {
        for (b, (v, q)) in m.b.iter_mut().zip(vol.iter().zip(&self.cells)) {
            *b += v / dt * q[k];
        }
    }
}

/// The equation of `q` on `geom`: its boundary coefficients under the pressure conditions `pbc` and its source per cell,
/// `-V s` in a space that no pressure is given to. `rho = None` is a density of one.
pub(crate) fn equation(
    geom: &FvGeometry,
    pbc: &PressureBc,
    jump: &Jump,
    rho: Option<&[f64]>,
) -> (PressureBc, Vec<f64>) {
    let ni = geom.n_internal;
    let own = geom.mesh.owner();
    let density = |c: usize| rho.map_or(1.0, |r| r[c]);
    let mut bc = pbc.clone();
    for (i, (c, d)) in bc.coeffs.iter_mut().zip(&jump.0).enumerate() {
        let g = if pbc.fixed_u[i] && pbc.coupled[i].is_none() {
            density(own[ni + i]) * d
        } else {
            0.0
        };
        (c.b, c.d) = (geom.dn[i] * g, g);
    }
    let vol = geom.mesh.cell_volumes();
    let closed = closed_spaces(geom, &bc);
    let space = |c: usize| geom.spaces.as_ref().map_or(0, |s| s.of[c]);
    let (mut net, mut whole) = (vec![0.0; closed.len()], vec![0.0; closed.len()]);
    let sf = geom.mesh.face_area_vectors();
    for (i, d) in jump.0.iter().enumerate() {
        net[space(own[ni + i])] += d * vec3::norm(sf[ni + i]);
    }
    for (c, v) in vol.iter().enumerate() {
        whole[space(c)] += v;
    }
    let of = |(c, v): (usize, &f64)| match space(c) {
        s if closed[s] => -v * net[s] / whole[s],
        _ => 0.0,
    };
    let source = vol.iter().enumerate().map(of).collect();
    (bc, source)
}

/// The change of the cells and faces that belongs to `q`.
/// `rows` sets the gradient of the cells that have no equation of their own (overset); nothing elsewhere.
pub(crate) fn shift(
    geom: &FvGeometry,
    bc: &PressureBc,
    q: &[f64],
    non_orthogonal: bool,
    rows: impl FnOnce(&mut [Vec3]),
) -> Shift {
    let one = vec![1.0; geom.mesh.n_faces()];
    let none = vec![0.0; geom.mesh.n_faces()];
    let ub = vec![vec3::ZERO; geom.mesh.n_boundary_faces()];
    // `phi - S . grad q`, by the operator of the pressure equation
    let flux = corrected_flux(geom, &one, bc, &none, q, &ub, non_orthogonal);
    let mut cells = crate::gradient::green_gauss(geom, q, &boundary_values_pbc(geom, bc, q), 0);
    for g in &mut cells {
        for (x, active) in g.iter_mut().zip(geom.active) {
            if !active {
                *x = 0.0;
            }
        }
    }
    rows(&mut cells);
    let along: Vec<Vec<f64>> = (0..3)
        .map(|k| face_interpolate(geom, &cells.iter().map(|g| g[k]).collect::<Vec<f64>>()))
        .collect();
    let sf = geom.mesh.face_area_vectors();
    let defect = (0..geom.n_internal)
        .map(|f| -flux[f] - (0..3).map(|k| along[k][f] * sf[f][k]).sum::<f64>())
        .collect();
    Shift { cells, defect }
}

/// Solve for the shift of `jump`. `density`: the cell density, with `1/(rho c^2 h^2)` where the pressure moves the density.
pub(crate) fn solve(
    geom: &FvGeometry,
    pbc: &PressureBc,
    jump: &Jump,
    density: Option<(&[f64], Option<&[f64]>)>,
    ctl: &PressureControls,
) -> Shift {
    let (mut bc, source) = equation(geom, pbc, jump, density.map(|d| d.0));
    let stiff = density.and_then(|d| d.1);
    let slope: Option<Vec<f64>> = stiff.map(|k| k.iter().zip(geom.mesh.cell_volumes()).map(|(k, v)| -k * v).collect());
    if slope.is_some() {
        // the level of `q` is given by the density; a coefficient that is not zero keeps the solver from holding a cell
        for (c, cp) in bc.coeffs.iter_mut().zip(&bc.coupled) {
            if c.c == 0.0 && cp.is_none() {
                c.c = -f64::MIN_POSITIVE;
            }
        }
    }
    let source = if slope.is_some() {
        vec![0.0; source.len()]
    } else {
        source
    };
    let mut q = vec![0.0; geom.n_cells()];
    let still = vec![0.0; geom.mesh.n_faces()];
    let gamma = match density {
        Some((rho, _)) => face_interpolate(geom, &rho.iter().map(|r| 1.0 / r).collect::<Vec<f64>>()),
        None => vec![1.0; geom.mesh.n_faces()],
    };
    solve_pressure_parts_src_k(
        geom,
        &gamma,
        &bc,
        &still,
        &mut q,
        &PressureControls {
            p_ref: (ctl.p_ref.0, 0.0),
            ..*ctl
        },
        false,
        Some(&source),
        slope.as_deref(),
    );
    shift(geom, &bc, &q, ctl.non_orth_correctors > 0, |_| {})
}
