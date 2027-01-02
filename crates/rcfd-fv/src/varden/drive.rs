//! What drives and heats a gas besides its boundaries: a given acceleration, sources of heat, and their balance (F-1831,
//! ADR 1887).

use super::{DensityMode, VarDensitySolver};
use crate::simple::BodyForce;
use rcfd_core::vec3;

/// Where the heat of a steady run goes, in W for the depth of the mesh. What leaves is positive in `walls` and `openings`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct EnergyBalance {
    /// From the sources of heat.
    pub sources: f64,
    /// From friction and, in compressible mode, the work of the given acceleration; 0 without viscous heating.
    pub friction: f64,
    /// Out through the faces that no gas passes.
    pub walls: f64,
    /// Out through the other faces, by conduction and with the gas.
    pub openings: f64,
}

impl EnergyBalance {
    /// What the other parts leave over; 0 in a settled run.
    pub fn rest(&self) -> f64 {
        self.sources + self.friction - self.walls - self.openings
    }
}

impl VarDensitySolver {
    /// The force per volume of gravity and of the given acceleration, `None` without both. In low-Mach mode the reference
    /// density is taken off gravity, which then is buoyancy, and not off the acceleration, which drives the flow.
    pub(super) fn body(&self, rho_b: &[f64]) -> Option<BodyForce> {
        let (g, s) = (&self.geom, &self.settings);
        let part = |a: vec3::Vec3, shift: f64| {
            (vec3::norm(a) > 0.0).then(|| {
                let cells: Vec<f64> = self.rho.iter().map(|r| r - shift).collect();
                let bnd: Vec<f64> = rho_b.iter().map(|r| r - shift).collect();
                BodyForce::from_scalar(g, &cells, &bnd, a)
            })
        };
        let buoyancy = match s.mode {
            DensityMode::Compressible => 0.0,
            DensityMode::LowMach => self.rho_ref,
        };
        match (part(s.gravity, buoyancy), part(s.body_force, 0.0)) {
            (Some(mut a), Some(b)) => {
                for (x, y) in a.cell.iter_mut().zip(&b.cell) {
                    *x = vec3::add(*x, *y);
                }
                for (x, y) in a.face.iter_mut().zip(&b.face) {
                    *x += y;
                }
                Some(a)
            }
            (a, b) => a.or(b),
        }
    }

    /// The work of the given acceleration in cell `c`, W/m^3.
    pub(super) fn drive_power(&self, c: usize) -> f64 {
        self.rho[c] * vec3::dot(self.settings.body_force, self.u.values[c])
    }

    /// The balance of the energy equation as its last sweep took it, for a run without a time step.
    pub fn energy_balance(&self) -> EnergyBalance {
        let (g, s) = (&self.geom, &self.settings);
        let (mesh, vol) = (&g.mesh, g.mesh.cell_volumes());
        let compressible = s.mode == DensityMode::Compressible;
        let mut out = EnergyBalance::default();
        for c in 0..g.n_cells() {
            let given = self.sources.as_ref().map_or(0.0, |src| src.energy[c]);
            out.sources += vol[c] * (s.heat_source + given);
            if s.viscous_heating && compressible {
                out.friction += vol[c] * self.drive_power(c);
            }
        }
        if s.viscous_heating {
            out.friction += self.viscous_source(compressible).iter().sum::<f64>();
        }
        // the energy variable and what one unit of it is in J/kg
        let (field, unit) = if compressible {
            (&self.h, 1.0)
        } else {
            (&self.t, s.gas.cp)
        };
        let bc = field.boundary_coeffs(g);
        let (tb, ub) = (self.t.boundary_values(g), self.u.boundary_values(g));
        for patch in mesh.patches() {
            if patch.kind == rcfd_mesh::PatchKind::Cyclic {
                continue;
            }
            for f in patch.faces().filter(|&f| !g.empty[f]) {
                let (i, o) = (f - g.n_internal, mesh.owner()[f]);
                let mut slope = bc[i].gradient(field.values[o]);
                if compressible {
                    let u = self.u.values[o];
                    slope -= 0.5 * (vec3::dot(ub[i], ub[i]) - vec3::dot(u, u)) / g.dn[i];
                }
                let mut gamma = s.k.at(tb[i]) / s.gas.cp;
                if let Some(e) = &self.eddy {
                    gamma += e.heat_faces[f];
                }
                let conduction = -gamma * vec3::norm(mesh.face_area_vectors()[f]) * slope * unit;
                if self.phi[f] == 0.0 {
                    out.walls += conduction;
                } else {
                    out.openings += conduction + self.phi[f] * bc[i].value(field.values[o]) * unit;
                }
            }
        }
        out
    }
}
