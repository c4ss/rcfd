//! A given temperature in a layout (F-1664, ADR 1746 T1 to T3): the load of the heat, its energy and their slopes.

use super::{failed, Grid};
use crate::error::Result;
use crate::hex8x::{element_data, element_thermal_energy, element_thermal_load};
use crate::mesh::SolidFormulation;
use crate::model::Material;
use rayon::prelude::*;

/// A temperature that does not depend on the part.
#[derive(Debug, Clone, PartialEq)]
pub struct Heat {
    /// The temperature of each node above that without stress, K.
    pub change: Vec<f64>,
    /// The expansion coefficient, 1/K.
    pub expansion: f64,
    /// The weight of twice its elastic energy in the sum that is made small.
    pub weight: f64,
}

/// Twice the elastic energy of the heat, J.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeatEnergy {
    /// Of the part.
    pub part: f64,
    /// Of the part without its skin.
    pub thin: f64,
    /// Of the full block.
    pub block: f64,
}

/// The heat on the full cells of a grid.
#[derive(Debug, Clone)]
pub(super) struct HeatCells {
    pub(super) heat: Heat,
    /// The load on the 24 components of a full cell for one kelvin at each of its 8 nodes.
    loads: Vec<[f64; 24]>,
    /// Twice the energy of each full cell whose nodes are held.
    pub(super) held: Vec<f64>,
}

impl HeatCells {
    pub(super) fn new(grid: &Grid, youngs_modulus: f64, poisson_ratio: f64, heat: Heat) -> Result<HeatCells> {
        let fits = heat.change.len() == grid.nodes() && heat.change.iter().all(|t| t.is_finite());
        if !fits || !heat.expansion.is_finite() || !(heat.weight.is_finite() && heat.weight > 0.0) {
            return Err(failed(
                "the heat needs a temperature for each node, an expansion and a positive weight",
            ));
        }
        let corners = Grid::CORNERS.map(|c| [0, 1, 2].map(|a| c[a] as f64 * grid.cell[a]));
        let material = Material::isotropic_elastic(youngs_modulus, poisson_ratio, 0.0, heat.expansion)?;
        let strains = |change: &[f64; 8]| -> Result<_> {
            let (ds, eth) = element_data(&material, None, 0, &corners, Some(change))?;
            Ok((ds, eth.expect("a temperature was given")))
        };
        let of = |a: usize, b: usize| {
            let mut change = [0.0; 8];
            change[a] += 0.5;
            change[b] += 0.5;
            change
        };
        let mut loads = Vec::with_capacity(8);
        // the energy is a quadratic form of the 8 temperatures: its matrix from the values at (a + b) / 2
        let mut squares = [[0.0; 8]; 8];
        for a in 0..8 {
            let (ds, eth) = strains(&of(a, a))?;
            let load = element_thermal_load(SolidFormulation::Incompatible, &corners, &ds, &eth)?;
            loads.push(std::array::from_fn(|i| load[i]));
            for (b, square) in squares[a].iter_mut().enumerate() {
                let (ds, eth) = strains(&of(a, b))?;
                *square = element_thermal_energy(&corners, &ds, &eth)?;
            }
        }
        let matrix: [[f64; 8]; 8] = std::array::from_fn(|a| {
            std::array::from_fn(|b| 2.0 * squares[a][b] - 0.5 * (squares[a][a] + squares[b][b]))
        });
        let held = (0..grid.cells())
            .into_par_iter()
            .map(|c| {
                let t = grid.nodes_of(c).map(|n| heat.change[n]);
                let rows = matrix.iter().zip(&t);
                rows.map(|(row, ta)| ta * row.iter().zip(&t).map(|(m, tb)| m * tb).sum::<f64>())
                    .sum()
            })
            .collect();
        Ok(HeatCells { heat, loads, held })
    }

    /// The load of a full cell on its 24 components.
    fn cell_load(&self, nodes: &[usize; 8]) -> [f64; 24] {
        let mut out = [0.0; 24];
        for (load, &node) in self.loads.iter().zip(nodes) {
            let t = self.heat.change[node];
            out.iter_mut().zip(load).for_each(|(o, l)| *o += t * l);
        }
        out
    }

    /// The load of the cells with the stiffness `factor` of each.
    pub(super) fn load(&self, grid: &Grid, factor: &[f64]) -> Vec<f64> {
        let mut out = vec![0.0; 3 * grid.nodes()];
        // node by node, so that the sums do not depend on the threads
        out.par_chunks_exact_mut(3).enumerate().for_each(|(node, f)| {
            for (c, own) in grid.cells_of(node) {
                if factor[c] != 0.0 {
                    let load = self.cell_load(&grid.nodes_of(c));
                    (0..3).for_each(|a| f[a] += factor[c] * load[3 * own + a]);
                }
            }
        });
        out
    }

    /// Twice the work of the load of the full cell `c` on the displacements `v`.
    pub(super) fn twice_work(&self, nodes: &[usize; 8], v: &[f64]) -> f64 {
        let load = self.cell_load(nodes);
        let work = nodes.iter().enumerate().map(|(k, &node)| {
            let at = |a: usize| load[3 * k + a] * v[3 * node + a];
            at(0) + at(1) + at(2)
        });
        2.0 * work.sum::<f64>()
    }
}
