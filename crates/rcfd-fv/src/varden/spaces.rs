//! The pressure level of every separate space of the mesh (F-1509, ADR 1673 amendment 5): in low-Mach mode one uniform
//! pressure each, in compressible mode one mass each. A mesh without [`crate::FvGeometry::spaces`] is one space, number 0.

use super::VarDensitySolver;
use crate::pressure::{closed_spaces, PressureBc};

impl VarDensitySolver {
    /// The space of cell `c`.
    pub(super) fn space_of(&self, c: usize) -> usize {
        self.geom.spaces.as_ref().map_or(0, |s| s.of[c])
    }

    /// The spaces whose pressure level no condition gives.
    pub(super) fn without_level(&self, pbc: &PressureBc) -> Vec<usize> {
        let closed = closed_spaces(&self.geom, pbc);
        (0..closed.len()).filter(|&s| closed[s]).collect()
    }

    /// The thermodynamic pressure of the space `s`.
    pub(super) fn level(&self, s: usize) -> f64 {
        self.p_spaces.get(s).copied().unwrap_or(self.p_th)
    }

    /// The thermodynamic pressure in cell `c`.
    pub(super) fn level_at(&self, c: usize) -> f64 {
        self.level(self.space_of(c))
    }

    /// The thermodynamic pressure of every space.
    pub fn p_levels(&self) -> Vec<f64> {
        if self.p_spaces.is_empty() {
            vec![self.p_th]
        } else {
            self.p_spaces.clone()
        }
    }

    pub(super) fn set_level(&mut self, s: usize, p: f64) {
        let mut all = self.p_levels();
        all[s] = p;
        self.set_levels(&all);
    }

    pub(super) fn set_levels(&mut self, all: &[f64]) {
        match &self.geom.spaces {
            None => self.p_th = all[0],
            Some(s) => {
                let sum: f64 = all.iter().zip(&s.volume).map(|(p, v)| p * v).sum();
                self.p_th = sum / s.volume.iter().sum::<f64>();
                self.p_spaces = all.to_vec();
            }
        }
    }

    /// Adds `shift` to the pressure of the cells of space `s`.
    pub(super) fn shift_pressure(&mut self, s: usize, shift: f64) {
        let of = self.geom.spaces.clone();
        for (c, p) in self.p.values.iter_mut().enumerate() {
            if of.as_ref().map_or(true, |o| o.of[c] == s) {
                *p += shift;
            }
        }
    }

    /// The mass of every space (kg per unit depth of the mesh).
    pub fn masses(&self) -> Vec<f64> {
        if self.geom.spaces.is_none() {
            return vec![self.total_mass()];
        }
        self.sums(|c| self.rho[c] * self.geom.mesh.cell_volumes()[c])
    }

    /// The mass flux through the boundary of every space (kg/s, positive out of it).
    pub fn boundary_flows(&self) -> Vec<f64> {
        let g = &self.geom;
        let mut out = vec![0.0; g.spaces.as_ref().map_or(1, |s| s.count())];
        for f in (g.n_internal..g.mesh.n_faces()).filter(|&f| !g.empty[f]) {
            out[self.space_of(g.mesh.owner()[f])] += self.phi[f];
        }
        out
    }

    fn sums(&self, of: impl Fn(usize) -> f64) -> Vec<f64> {
        let mut out = vec![0.0; self.geom.spaces.as_ref().map_or(1, |s| s.count())];
        for c in 0..self.geom.n_cells() {
            out[self.space_of(c)] += of(c);
        }
        out
    }
}
