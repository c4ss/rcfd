//! The largest stress in the aim of a layout, as a study (F-1664, ADR 1746 amendments 7 and 8, step P3): the p-norm over the
//! cells and load cases of the root of the density times the von Mises stress in the middle of the full cell. The relaxation
//! by a power of the density and the p-norm are those of Deng, Vulimiri and To, arXiv 2104.01210, equations 4 to 9.

use super::{Grid, Keep};
use rayon::prelude::*;

/// The power of the norm.
const POWER: i32 = 8;

/// The term `weight * scale * S` that is added to the compliance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Term {
    pub(super) weight: f64,
    /// The compliance over the stress of the first round, J/Pa.
    pub(super) scale: f64,
}

/// The stresses of all cells for one load case.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cells<'a> {
    pub(super) grid: &'a Grid,
    pub(super) keep: &'a [Keep],
    pub(super) shear_modulus: f64,
    /// The densities that carry the stress.
    pub(super) rho: &'a [f64],
}

impl Cells<'_> {
    /// The gradient of the shape function of each corner in the middle of the cell. The incompatible modes have none there.
    fn gradients(&self) -> [[f64; 3]; 8] {
        let cell = self.grid.cell;
        Grid::CORNERS.map(|k| [0, 1, 2].map(|a| (2.0 * k[a] as f64 - 1.0) / (4.0 * cell[a])))
    }

    /// The part of the stress of the full cell `c` that changes its shape, and its von Mises stress.
    fn stress(&self, c: usize, u: &[f64]) -> ([[f64; 3]; 3], f64) {
        let mut slope = [[0.0; 3]; 3];
        for (node, by) in self.grid.nodes_of(c).into_iter().zip(self.gradients()) {
            for (a, row) in slope.iter_mut().enumerate() {
                (0..3).for_each(|b| row[b] += u[3 * node + a] * by[b]);
            }
        }
        let mean = (slope[0][0] + slope[1][1] + slope[2][2]) / 3.0;
        let g = self.shear_modulus;
        let s: [[f64; 3]; 3] = std::array::from_fn(|a| {
            std::array::from_fn(|b| g * (slope[a][b] + slope[b][a]) - if a == b { 2.0 * g * mean } else { 0.0 })
        });
        let square: f64 = s.iter().flatten().map(|v| v * v).sum();
        (s, (1.5 * square).sqrt())
    }

    /// For each cell the stress to the power, without the density.
    pub(super) fn powers(&self, u: &[f64]) -> Vec<f64> {
        let of = |c: usize| match self.keep[c] {
            Keep::Empty => 0.0,
            _ => self.stress(c, u).1.powi(POWER),
        };
        (0..self.keep.len()).into_par_iter().map(of).collect()
    }

    /// The sum of `powers` with the densities.
    pub(super) fn sum(&self, powers: &[f64]) -> f64 {
        let of = |(v, r): (&f64, &f64)| v * r.powi(POWER / 2);
        powers.iter().zip(self.rho).map(of).sum()
    }

    /// The slope of the norm `(sum)^(1/p)` in the density of cell `c` while nothing moves.
    pub(super) fn by_density(&self, c: usize, powers: &[f64], outer: f64) -> f64 {
        0.5 * outer * self.rho[c].powi(POWER / 2 - 1) * powers[c]
    }

    /// The slope of the norm in the displacements.
    pub(super) fn by_displacement(&self, u: &[f64], outer: f64) -> Vec<f64> {
        let by = self.gradients();
        let mut out = vec![0.0; u.len()];
        // node by node, so that the sums do not depend on the threads
        out.par_chunks_exact_mut(3).enumerate().for_each(|(node, f)| {
            for (c, own) in self.grid.cells_of(node) {
                if self.keep[c] == Keep::Empty {
                    continue;
                }
                let (s, mises) = self.stress(c, u);
                let factor = outer * self.rho[c].powi(POWER / 2) * mises.powi(POWER - 2) * 3.0 * self.shear_modulus;
                (0..3).for_each(|a| f[a] += factor * (0..3).map(|b| s[a][b] * by[own][b]).sum::<f64>());
            }
        });
        out
    }
}

/// The norm of the sum, and the factor `sum^(1/p - 1)` of its slopes.
pub(super) fn norm(sum: f64) -> (f64, f64) {
    let norm = sum.powf(1.0 / f64::from(POWER));
    (norm, if sum > 0.0 { norm / sum } else { 0.0 })
}
