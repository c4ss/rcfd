//! The layout of a part: from a block of equal cells, its held places, weighted load cases and a share of the volume, the
//! material is kept where it carries (F-1663, ADR 1745).
//!
//! Each design cell has a number between 0 and 1. It is filtered by a cone and projected twice ([`filter`]): at the
//! threshold 0.5 to the density of the part, and at a higher one to the part without its skin. The compliance of the part
//! without its skin is made small while the part has the volume asked for, so a wall that would vanish with its skin does not
//! pay. The method is that of Lazarov, Wang and Sigmund (2016, doi 10.1007/s00419-015-1106-4, equations 41 to 43) with the
//! volume on the part itself; the stiffness law, the projection and the update are equations 1 to 11 of Ferrari and Sigmund
//! (arXiv 2005.05436). With a mould the filtered field goes through one more step ([`mould`], F-1664, ADR 1746).

pub mod filter;
pub mod heat;
pub mod mould;
pub mod multigrid;
mod stress;
pub mod surface;

use crate::error::{FemError, Result};
use crate::hex8x::element_stiffness;
use crate::material::isotropic_elasticity;
use crate::mesh::SolidFormulation;
use filter::{project, project_slope, radius_of_wall, Filter};
use heat::{Heat, HeatCells, HeatEnergy};
use mould::{Mould, Moulded, Sweeps, Swept};
use multigrid::{dot, Multigrid};
use rayon::prelude::*;
use rcfd_core::vec3::{cross, sub, Vec3};
use std::time::Instant;

/// The stiffness of an empty design cell over that of a full one.
const LEAST_STIFFNESS: f64 = 1e-6;
/// The threshold of the density of the part.
const PART: f64 = 0.5;
/// The relative residual of the solves of a round.
const ROUND_TOLERANCE: f64 = 1e-5;
/// The relative residual of the last solves.
const LAST_TOLERANCE: f64 = 1e-8;
/// The iterations of a solve that the time told before the start counts with.
const EXPECTED_ITERATIONS: f64 = 28.0;

pub(crate) fn failed(reason: impl Into<String>) -> FemError {
    FemError::Solver {
        solver: "layout",
        reason: reason.into(),
    }
}

/// A block of equal cells. Cells and nodes are numbered along x first and z last, as [`crate::builders::hex_box`] does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grid {
    /// The cells along each axis.
    pub n: [usize; 3],
    /// The edges of a cell, m.
    pub cell: [f64; 3],
    /// The corner with the lowest coordinates.
    pub origin: Vec3,
}

impl Grid {
    /// The corners of a cell in the order of the nodes of a Hex8.
    pub const CORNERS: [[usize; 3]; 8] = [
        [0, 0, 0],
        [1, 0, 0],
        [1, 1, 0],
        [0, 1, 0],
        [0, 0, 1],
        [1, 0, 1],
        [1, 1, 1],
        [0, 1, 1],
    ];

    /// The number of cells.
    pub fn cells(&self) -> usize {
        self.n.iter().product()
    }

    /// The number of nodes.
    pub fn nodes(&self) -> usize {
        self.n.iter().map(|n| n + 1).product()
    }

    /// The place of cell `c` along the axes.
    pub fn at(&self, c: usize) -> [usize; 3] {
        [c % self.n[0], c / self.n[0] % self.n[1], c / (self.n[0] * self.n[1])]
    }

    /// The number of the cell at a place.
    pub fn cell_index(&self, at: [usize; 3]) -> usize {
        at[0] + self.n[0] * (at[1] + self.n[1] * at[2])
    }

    /// The number of the node at a place.
    pub fn node_index(&self, at: [usize; 3]) -> usize {
        at[0] + (self.n[0] + 1) * (at[1] + (self.n[1] + 1) * at[2])
    }

    /// The nodes of cell `c`.
    pub fn nodes_of(&self, c: usize) -> [usize; 8] {
        let at = self.at(c);
        Self::CORNERS.map(|k| self.node_index([0, 1, 2].map(|a| at[a] + k[a])))
    }

    /// The cells at a node, each with the number of the node in it.
    pub fn cells_of(&self, node: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        let m = [self.n[0] + 1, self.n[1] + 1];
        let at = [node % m[0], node / m[0] % m[1], node / (m[0] * m[1])];
        Self::CORNERS.iter().enumerate().filter_map(move |(k, corner)| {
            let inside = (0..3).all(|a| at[a] >= corner[a] && at[a] - corner[a] < self.n[a]);
            inside.then(|| (self.cell_index([0, 1, 2].map(|a| at[a] - corner[a])), k))
        })
    }

    /// The cells that touch a node and those whose middle is within `distance` of it.
    fn cells_near(&self, node: usize, distance: f64) -> Vec<usize> {
        let p = self.node_place(node);
        let range = |a: usize| {
            let at = (p[a] - self.origin[a]) / self.cell[a];
            let reach = (distance / self.cell[a]).max(1.0);
            (at - reach).round().max(0.0) as usize..((at + reach).round() as usize).min(self.n[a])
        };
        let mut out: Vec<usize> = self.cells_of(node).map(|(c, _)| c).collect();
        for k in range(2) {
            for j in range(1) {
                for i in range(0) {
                    let c = self.cell_index([i, j, k]);
                    let d = sub(self.centre(c), p);
                    if dot(&d, &d) <= distance * distance * (1.0 + 1e-9) {
                        out.push(c);
                    }
                }
            }
        }
        out
    }

    /// The place of a node.
    pub fn node_place(&self, node: usize) -> Vec3 {
        let m = [self.n[0] + 1, self.n[1] + 1];
        let at = [node % m[0], node / m[0] % m[1], node / (m[0] * m[1])];
        [0, 1, 2].map(|a| self.origin[a] + at[a] as f64 * self.cell[a])
    }

    /// The middle of a cell.
    pub fn centre(&self, c: usize) -> Vec3 {
        let at = self.at(c);
        [0, 1, 2].map(|a| self.origin[a] + (at[a] as f64 + 0.5) * self.cell[a])
    }

    /// The volume of a cell.
    pub fn cell_volume(&self) -> f64 {
        self.cell.iter().product()
    }
}

/// What may become of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// Its density is looked for.
    Design,
    /// It stays full.
    Full,
    /// It stays empty.
    Empty,
}

/// Loads that act together.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadCase {
    /// The weight of its compliance.
    pub weight: f64,
    /// The force on each node, three components each.
    pub force: Vec<f64>,
}

/// What is asked.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// The block.
    pub grid: Grid,
    /// What may become of each cell. A design cell that touches a loaded node is kept full.
    pub keep: Vec<Keep>,
    /// The held components, three for each node.
    pub held: Vec<bool>,
    /// The load cases.
    pub cases: Vec<LoadCase>,
    /// Young's modulus.
    pub youngs_modulus: f64,
    /// Poisson's ratio.
    pub poisson_ratio: f64,
    /// The volume of the part over that of the block without its empty cells.
    pub volume_share: f64,
    /// The thinnest wall, m.
    pub smallest_wall: f64,
}

/// How it is looked for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// The number of rounds.
    pub rounds: usize,
    /// The threshold of the part without its skin.
    pub skin: f64,
    /// The radius of the filter; `None`: from the smallest wall.
    pub radius: Option<f64>,
    /// The greatest sharpness of the projection.
    pub sharpest: f64,
    /// The damped steps before and after each coarser level of the solver.
    pub steps: usize,
    /// The mould that must leave the part; `None`: none.
    pub mould: Option<Mould>,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            rounds: 80,
            skin: 0.65,
            radius: None,
            sharpest: 32.0,
            steps: 1,
            mould: None,
        }
    }
}

/// The penalty, the sharpness of the projection and the move limit of a round.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stage {
    /// The power of the density in the stiffness.
    pub penalty: f64,
    /// The sharpness of the projection.
    pub sharpness: f64,
    /// The largest change of a cell in a round.
    pub limit: f64,
}

impl Options {
    /// The stage of a round, counted from 0 (ADR 1745 D8).
    pub fn stage(&self, round: usize) -> Stage {
        let step = 10 * round.min(self.rounds.saturating_sub(1)) / self.rounds.max(1);
        let (penalty, sharpness, limit) = match step {
            0..=4 => (1.0 + 0.5 * step as f64, 1.0, 0.2),
            5 => (3.0, 2.0, 0.2),
            6 => (3.0, 4.0, 0.2),
            7 => (3.0, 8.0, 0.1),
            8 => (3.0, 16.0, 0.1),
            _ => (3.0, 32.0, 0.05),
        };
        Stage {
            penalty,
            sharpness: f64::min(sharpness, self.sharpest),
            limit,
        }
    }
}

/// Where a run stands after a round: all that the next round needs.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// The rounds done.
    pub round: usize,
    /// The number of each cell; that of a cell which is not designed has no meaning.
    pub x: Vec<f64>,
    /// The last displacements of each load case, and after them those of the heat.
    pub displacements: Vec<Vec<f64>>,
    /// What each round gave.
    pub history: Vec<Round>,
}

/// What a round gave.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Round {
    /// What is made small, for the part without its skin before the update, J: the weighted compliance, and with heat its
    /// weighted energy.
    pub compliance: f64,
    /// The volume of the part after the update, over that asked for.
    pub volume: f64,
    /// The mean change of a design cell.
    pub change: f64,
    /// The iterations of all solves.
    pub iterations: usize,
}

/// The densities that belong to the numbers of the cells.
#[derive(Debug, Clone, PartialEq)]
pub struct Densities {
    /// The filtered field, after the step of the mould if there is one.
    pub filtered: Vec<f64>,
    /// The part.
    pub part: Vec<f64>,
    /// The part without its skin.
    pub thin: Vec<f64>,
}

/// The compliance and its slopes.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    /// The weighted compliance of the part without its skin, J.
    pub compliance: f64,
    /// The volume of the part, in cells.
    pub volume: f64,
    /// The slope of the compliance in the number of each cell; 0 for a cell that is not designed.
    pub compliance_slope: Vec<f64>,
    /// The slope of the volume.
    pub volume_slope: Vec<f64>,
    /// The weighted energy of the heat (ADR 1746 T2), J; 0 without heat.
    pub heat: f64,
    /// Its slope, never below 0 but for the rounding; empty without heat.
    pub heat_slope: Vec<f64>,
    /// The norm of the stresses, Pa, and its term in the sum that is made small, J; 0 without one.
    pub stress: [f64; 2],
    /// The slope of the term; empty without one.
    pub stress_slope: Vec<f64>,
    /// The iterations of all solves.
    pub iterations: usize,
}

/// The end of a run.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    /// The densities.
    pub densities: Densities,
    /// The compliance `f . u` of each case for the part, J.
    pub part: Vec<f64>,
    /// The same without its skin.
    pub thin: Vec<f64>,
    /// The same for the full block.
    pub block: Vec<f64>,
    /// The volume of the part over that of the block without its empty cells.
    pub volume_share: f64,
    /// For each case whether the part carries it: every loaded node is on a piece that cannot move, of cells of at least half
    /// density that hang together by their faces.
    pub connected: Vec<bool>,
    /// `4 rho (1 - rho)`, the mean over the design cells: 0 with only full and empty cells.
    pub half_density: f64,
    /// What the mould leaves open; `None` without one.
    pub moulded: Option<Moulded>,
    /// The energy of the heat; `None` without it.
    pub heat: Option<HeatEnergy>,
}

/// A problem that is ready to run.
#[derive(Debug, Clone)]
pub struct Layout {
    problem: Problem,
    options: Options,
    filter: Filter,
    /// The filter of the rounds before the projection sharpens: the outside of the block is left out of every sum.
    early: Filter,
    /// The sweeps of the mould.
    mould: Option<Sweeps>,
    /// The given temperature.
    heat: Option<HeatCells>,
    /// The stress in the aim.
    stress: Option<stress::Term>,
    /// The stiffness of a full cell.
    matrix: Vec<f64>,
    /// The volume asked for, in cells.
    volume: f64,
}

impl Layout {
    /// Checks the problem and prepares the filter.
    pub fn new(mut problem: Problem, options: Options) -> Result<Layout> {
        let g = problem.grid;
        let (cells, nodes) = (g.cells(), g.nodes());
        let sizes = problem.keep.len() == cells
            && problem.held.len() == 3 * nodes
            && problem.cases.iter().all(|c| c.force.len() == 3 * nodes);
        if !sizes || cells == 0 || problem.cases.is_empty() {
            return Err(failed(
                "the cells, the held components and the forces must fit the grid",
            ));
        }
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !g.cell.iter().all(|&h| positive(h)) || !(problem.volume_share < 1.0 && positive(problem.volume_share)) {
            return Err(failed(
                "the cells need positive edges and the volume share must lie between 0 and 1",
            ));
        }
        if !problem
            .cases
            .iter()
            .all(|c| positive(c.weight) && c.force.iter().any(|&f| f != 0.0))
        {
            return Err(failed("each load case needs a positive weight and a force"));
        }
        let mut pads = Vec::new();
        for node in 0..nodes {
            let loaded = |c: &LoadCase| c.force[3 * node..3 * node + 3].iter().any(|&f| f != 0.0);
            let empty = |c: usize| problem.keep[c] == Keep::Empty;
            if problem.cases.iter().any(loaded) {
                if g.cells_of(node).all(|(c, _)| empty(c)) {
                    let p = g.node_place(node);
                    return Err(failed(format!("there is a load at {p:?}, where all cells are empty")));
                }
                pads.push(node);
            } else if problem.held[3 * node..3 * node + 3].iter().all(|&h| h) && g.cells_of(node).any(|(c, _)| empty(c))
            {
                pads.push(node);
            }
        }
        // the skin that is taken off for the solve must not cut the part from its loads and its bolts (D17)
        for &node in &pads {
            for c in g.cells_near(node, 0.5 * problem.smallest_wall) {
                if problem.keep[c] != Keep::Empty {
                    problem.keep[c] = Keep::Full;
                }
            }
        }
        held_together(&problem)?;
        let volume = problem.volume_share * problem.keep.iter().filter(|&&k| k != Keep::Empty).count() as f64;
        let full = problem.keep.iter().filter(|&&k| k == Keep::Full).count() as f64;
        if full >= volume {
            return Err(failed(format!(
                "the full places and the loaded cells are {full} cells, and the volume share allows {volume:.0}"
            )));
        }
        let radius = options
            .radius
            .unwrap_or_else(|| radius_of_wall(problem.smallest_wall, options.skin));
        if !positive(radius) {
            return Err(failed("the smallest wall must be positive"));
        }
        let keep = &problem.keep;
        let (open, feet) = open_sides(&g, &problem.held, radius);
        let mut holds = vec![false; cells];
        for &node in pads.iter().chain(&feet) {
            g.cells_near(node, radius).into_iter().for_each(|c| holds[c] = true);
        }
        let goes_on = |c: usize, side: usize| open[c] >> side & 1 == 1;
        let early = Filter::new(&g, radius, |_, _| true);
        let filter = Filter::with_holds(&g, radius, goes_on, &holds, |c| keep[c] == Keep::Empty);
        let corners = Grid::CORNERS.map(|c| [0, 1, 2].map(|a| c[a] as f64 * g.cell[a]));
        let elasticity = isotropic_elasticity(problem.youngs_modulus, problem.poisson_ratio);
        let matrix = element_stiffness(SolidFormulation::Incompatible, &corners, &elasticity)?;
        let mould = options.mould.map(|m| Sweeps::new(&g, m)).transpose()?;
        let layout = Layout {
            matrix: matrix.values().to_vec(),
            problem,
            options,
            filter,
            early,
            mould,
            heat: None,
            stress: None,
            volume,
        };
        if layout.mould.is_some() {
            // the full places alone, with what the mould must fill at them (ADR 1746 M9)
            let least = layout.densities(&vec![0.0; cells], options.sharpest).part;
            let least = least.iter().sum::<f64>();
            if least >= volume {
                return Err(failed(format!(
                    "the full places, the loaded cells and what the mould must fill at them are {least:.0} cells, and the \
                     volume share allows {volume:.0}"
                )));
            }
        }
        Ok(layout)
    }

    /// The same block with a given temperature (ADR 1746, amendment 2).
    pub fn with_heat(mut self, heat: Heat) -> Result<Layout> {
        let p = &self.problem;
        self.heat = Some(HeatCells::new(&p.grid, p.youngs_modulus, p.poisson_ratio, heat)?);
        Ok(self)
    }

    /// The same block with the stress in its aim: `J / J_0 + weight * S / S_0`, both over their values on the even start (ADR 1746,
    /// amendment 8). A study; no case file has it.
    pub fn with_stress(mut self, weight: f64) -> Result<Layout> {
        self.stress = Some(stress::Term { weight, scale: 1.0 });
        let mut start = self.start();
        let e = self.evaluate(
            &start.x,
            self.options.stage(0),
            &mut start.displacements,
            ROUND_TOLERANCE,
        )?;
        let scale = (e.compliance + e.heat) / e.stress[0];
        self.stress = Some(stress::Term { weight, scale });
        Ok(self)
    }

    /// The given temperature.
    pub fn heat(&self) -> Option<&Heat> {
        self.heat.as_ref().map(|h| &h.heat)
    }

    /// The number of solves of a round: one for each load case, one for the heat, and one more for each case for the stress.
    pub fn solves(&self) -> usize {
        let cases = self.problem.cases.len();
        cases + usize::from(self.heat.is_some()) + if self.stress.is_some() { cases } else { 0 }
    }

    /// The problem, with the cells at the loads kept full.
    pub fn problem(&self) -> &Problem {
        &self.problem
    }

    /// The options.
    pub fn options(&self) -> &Options {
        &self.options
    }

    /// The filter.
    pub fn filter(&self) -> &Filter {
        &self.filter
    }

    fn filter_of(&self, sharpness: f64) -> &Filter {
        if sharpness > 1.0 {
            &self.filter
        } else {
            &self.early
        }
    }

    /// The start: one number for all design cells, with the volume asked for.
    pub fn start(&self) -> State {
        let stage = self.options.stage(0);
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..40 {
            let x = 0.5 * (low + high);
            let part = self.densities(&vec![x; self.problem.keep.len()], stage.sharpness).part;
            if part.iter().sum::<f64>() < self.volume {
                low = x;
            } else {
                high = x;
            }
        }
        State {
            round: 0,
            x: vec![0.5 * (low + high); self.problem.keep.len()],
            displacements: vec![vec![0.0; self.problem.held.len()]; self.solves()],
            history: Vec::new(),
        }
    }

    /// The densities of the numbers `x` of the cells.
    pub fn densities(&self, x: &[f64], sharpness: f64) -> Densities {
        self.densities_and_sweeps(x, sharpness).0
    }

    /// The densities, and with a mould the field before its step and its sweeps.
    fn densities_and_sweeps(&self, x: &[f64], sharpness: f64) -> (Densities, Option<(Vec<f64>, Swept)>) {
        let keep = &self.problem.keep;
        let given: Vec<f64> = x
            .iter()
            .zip(keep)
            .map(|(&x, k)| match k {
                Keep::Design => x,
                Keep::Full => 1.0,
                Keep::Empty => 0.0,
            })
            .collect();
        let mut filtered = self.filter_of(sharpness).apply(&given);
        let mut swept = None;
        if let Some(sweeps) = &self.mould {
            filtered.iter_mut().zip(keep).for_each(|(y, k)| match k {
                Keep::Design => {}
                Keep::Full => *y = 1.0,
                Keep::Empty => *y = 0.0,
            });
            let all = sweeps.sweep_all(&filtered);
            let field = sweeps.field(&all);
            swept = Some((std::mem::replace(&mut filtered, field), all));
        }
        let at = |threshold: f64| {
            filtered
                .par_iter()
                .zip(keep)
                .map(|(&y, k)| match k {
                    Keep::Design => project(y, threshold, sharpness),
                    Keep::Full => 1.0,
                    Keep::Empty => 0.0,
                })
                .collect()
        };
        let densities = Densities {
            part: at(PART),
            thin: at(self.options.skin),
            filtered,
        };
        (densities, swept)
    }

    /// The stiffness of the block with the densities `rho`.
    pub fn stiffness(&self, rho: &[f64], penalty: f64) -> Result<Multigrid> {
        let (grid, held) = (&self.problem.grid, &self.problem.held);
        let factor = self.factors(rho, penalty);
        Multigrid::new(grid, &self.matrix, factor, held, self.options.steps)
    }

    /// The stiffness of each cell over that of a full one.
    fn factors(&self, rho: &[f64], penalty: f64) -> Vec<f64> {
        let factor = rho.iter().zip(&self.problem.keep).map(|(&r, k)| match k {
            Keep::Empty => 0.0,
            _ => LEAST_STIFFNESS + r.powf(penalty) * (1.0 - LEAST_STIFFNESS),
        });
        factor.collect()
    }

    /// The load of the heat on the nodes with the densities `rho`; `None` without heat.
    pub fn heat_load(&self, rho: &[f64], penalty: f64) -> Option<Vec<f64>> {
        let heat = self.heat.as_ref()?;
        Some(heat.load(&self.problem.grid, &self.factors(rho, penalty)))
    }

    /// Twice the elastic energy of the heat in cells of these densities, and the iterations of the solve, which starts from
    /// `v` and leaves its displacements there.
    fn heat_energy(
        &self,
        heat: &HeatCells,
        stiffness: &Multigrid,
        factor: &[f64],
        v: &mut [f64],
        tolerance: f64,
    ) -> Result<(f64, usize)> {
        let load = heat.load(&self.problem.grid, factor);
        let iterations = stiffness.solve(&load, v, tolerance)?.iterations;
        let held = factor.iter().zip(&heat.held).map(|(k, e)| k * e).sum::<f64>();
        Ok((held - dot(&load, v), iterations))
    }

    /// The compliance and the volume of the numbers `x` with their slopes; the solves start from `displacements` and leave
    /// theirs there.
    pub fn evaluate(
        &self,
        x: &[f64],
        stage: Stage,
        displacements: &mut [Vec<f64>],
        tolerance: f64,
    ) -> Result<Evaluation> {
        if displacements.len() != self.solves() {
            return Err(failed(
                "a round needs displacements for each load case and for the heat",
            ));
        }
        let (rho, swept) = self.densities_and_sweeps(x, stage.sharpness);
        let stiffness = self.stiffness(&rho.thin, stage.penalty)?;
        let (g, keep) = (&self.problem.grid, &self.problem.keep);
        let mut compliance = 0.0;
        let mut iterations = 0;
        let mut energy = vec![0.0; x.len()];
        for (case, u) in self.problem.cases.iter().zip(displacements.iter_mut()) {
            iterations += stiffness.solve(&case.force, u, tolerance)?.iterations;
            compliance += case.weight * dot(&case.force, u);
            let u = &*u;
            energy.par_iter_mut().enumerate().for_each(|(c, e)| {
                if keep[c] == Keep::Design {
                    *e += case.weight * self.cell_energy(&g.nodes_of(c), u);
                }
            });
        }
        let mut heat_energy = 0.0;
        let mut heated = Vec::new();
        if let (Some(heat), Some(v)) = (&self.heat, displacements.get_mut(self.problem.cases.len())) {
            let factor = self.factors(&rho.thin, stage.penalty);
            let (own, more) = self.heat_energy(heat, &stiffness, &factor, v, tolerance)?;
            iterations += more;
            heat_energy = heat.heat.weight * own;
            let v = &*v;
            let of_cell = |c: usize| {
                let nodes = g.nodes_of(c);
                heat.held[c] - heat.twice_work(&nodes, v) + self.cell_energy(&nodes, v)
            };
            heated = (0..x.len())
                .into_par_iter()
                .map(|c| match keep[c] {
                    Keep::Design => heat.heat.weight * of_cell(c),
                    _ => 0.0,
                })
                .collect();
        }
        let mut stress = [0.0; 2];
        let mut stressed = Vec::new();
        if let Some(term) = self.stress {
            let cells = stress::Cells {
                grid: g,
                keep,
                shear_modulus: 0.5 * self.problem.youngs_modulus / (1.0 + self.problem.poisson_ratio),
                rho: &rho.thin,
            };
            let cases = self.problem.cases.len();
            let (of_cases, others) = displacements.split_at_mut(self.solves() - cases);
            let of_cases = &of_cases[..cases];
            let powers: Vec<Vec<f64>> = of_cases.iter().map(|u| cells.powers(u)).collect();
            let (size, outer) = stress::norm(powers.iter().map(|p| cells.sum(p)).sum());
            let factor = term.weight * term.scale;
            stress = [size, factor * size];
            stressed = vec![0.0; x.len()];
            for ((u, other), powers) in of_cases.iter().zip(others).zip(&powers) {
                let load = cells.by_displacement(u, outer);
                iterations += stiffness.solve(&load, other, tolerance)?.iterations;
                let other = &*other;
                stressed.par_iter_mut().enumerate().for_each(|(c, s)| {
                    if keep[c] == Keep::Design {
                        let stiffer = stage.penalty * rho.thin[c].powf(stage.penalty - 1.0) * (1.0 - LEAST_STIFFNESS);
                        let work = self.cell_work(&g.nodes_of(c), other, u);
                        *s += factor * (cells.by_density(c, powers, outer) - stiffer * work);
                    }
                });
            }
        }
        let slope = |threshold: f64, by_density: &(dyn Fn(usize) -> f64 + Sync)| {
            let of_filtered: Vec<f64> = (0..x.len())
                .into_par_iter()
                .map(|c| match keep[c] {
                    Keep::Design => project_slope(rho.filtered[c], threshold, stage.sharpness) * by_density(c),
                    _ => 0.0,
                })
                .collect();
            let of_filtered = self.before_mould(of_filtered, swept.as_ref());
            let mut s = self.filter_of(stage.sharpness).apply_transposed(&of_filtered);
            s.iter_mut().zip(keep).for_each(|(s, k)| {
                if *k != Keep::Design {
                    *s = 0.0;
                }
            });
            s
        };
        let softer =
            |c: usize| -stage.penalty * rho.thin[c].powf(stage.penalty - 1.0) * (1.0 - LEAST_STIFFNESS) * energy[c];
        let hotter =
            |c: usize| stage.penalty * rho.thin[c].powf(stage.penalty - 1.0) * (1.0 - LEAST_STIFFNESS) * heated[c];
        let heat_slope = match heated.is_empty() {
            true => Vec::new(),
            false => slope(self.options.skin, &hotter),
        };
        Ok(Evaluation {
            compliance,
            volume: rho.part.iter().sum(),
            compliance_slope: slope(self.options.skin, &softer),
            volume_slope: slope(PART, &|_| 1.0),
            heat: heat_energy,
            heat_slope,
            stress,
            stress_slope: match stressed.is_empty() {
                true => Vec::new(),
                false => slope(self.options.skin, &|c| stressed[c]),
            },
            iterations,
        })
    }

    /// The slopes in the field before the step of the mould from those after it.
    fn before_mould(&self, slopes: Vec<f64>, swept: Option<&(Vec<f64>, Swept)>) -> Vec<f64> {
        let (Some(sweeps), Some((before, all))) = (&self.mould, swept) else {
            return slopes;
        };
        let mut slopes = sweeps.transposed(before, all, &slopes);
        // full and empty places stand still
        slopes.iter_mut().zip(&self.problem.keep).for_each(|(s, k)| {
            if *k != Keep::Design {
                *s = 0.0;
            }
        });
        slopes
    }

    /// `u . K u` of a full cell.
    fn cell_energy(&self, nodes: &[usize; 8], u: &[f64]) -> f64 {
        self.cell_work(nodes, u, u)
    }

    /// `v . K u` of a full cell.
    fn cell_work(&self, nodes: &[usize; 8], v: &[f64], u: &[f64]) -> f64 {
        let own = |u: &[f64]| -> [f64; 24] { std::array::from_fn(|i| u[3 * nodes[i / 3] + i % 3]) };
        let (v, u) = (own(v), own(u));
        let rows = self.matrix.chunks_exact(24).zip(&v);
        rows.map(|(row, v)| v * row.iter().zip(&u).map(|(k, u)| k * u).sum::<f64>())
            .sum()
    }

    /// One round: the solves, the slopes and the update of the cells.
    pub fn round(&self, state: &mut State) -> Result<Round> {
        let stage = self.options.stage(state.round);
        let e = self.evaluate(&state.x, stage, &mut state.displacements, ROUND_TOLERANCE)?;
        let (x, volume) = self.update(&state.x, &e, stage);
        let design = self.problem.keep.iter().filter(|&&k| k == Keep::Design).count();
        let change = x.iter().zip(&state.x).map(|(a, b)| (a - b).abs()).sum::<f64>() / design as f64;
        let round = Round {
            compliance: e.compliance + e.heat + e.stress[1],
            volume: volume / self.volume,
            change,
            iterations: e.iterations,
        };
        state.x = x;
        state.round += 1;
        state.history.push(round);
        Ok(round)
    }

    /// The numbers after the update and the volume of their part: each cell is multiplied by the root of its gain over the
    /// price of its volume and its loss by the heat, within the move limit, and the price is searched so that the volume is met.
    /// If the heat keeps the volume below it at every price, the lowest price is taken (ADR 1746 T4).
    fn update(&self, x: &[f64], e: &Evaluation, stage: Stage) -> (Vec<f64>, f64) {
        let keep = &self.problem.keep;
        let largest = e.volume_slope.iter().fold(0.0f64, |m, &v| m.max(v));
        let over_volume = |v: f64, c: usize| v.max(0.0) / e.volume_slope[c].max(1e-9 * largest);
        // the stress adds to the gain where its slope is negative and to the loss where it is positive
        let part = |slopes: &[f64], c: usize, sign: f64| slopes.get(c).map_or(0.0, |s| (sign * s).max(0.0));
        let gain: Vec<f64> = (0..x.len())
            .map(|c| over_volume(-e.compliance_slope[c] + part(&e.stress_slope, c, -1.0), c))
            .collect();
        let loss: Vec<f64> = match e.heat_slope.is_empty() && e.stress_slope.is_empty() {
            true => Vec::new(),
            false => (0..x.len())
                .map(|c| over_volume(part(&e.heat_slope, c, 1.0) + part(&e.stress_slope, c, 1.0), c))
                .collect(),
        };
        let at = |price: f64| -> (Vec<f64>, f64) {
            let new: Vec<f64> = (0..x.len())
                .into_par_iter()
                .map(|c| {
                    if keep[c] != Keep::Design {
                        return x[c];
                    }
                    let (low, high) = ((x[c] - stage.limit).max(0.0), (x[c] + stage.limit).min(1.0));
                    // a cell at zero can grow again
                    (x[c].max(1e-3) * (gain[c] / (loss.get(c).unwrap_or(&0.0) + price)).sqrt()).clamp(low, high)
                })
                .collect();
            let volume = self.densities(&new, stage.sharpness).part.iter().sum();
            (new, volume)
        };
        let design = || gain.iter().zip(keep).filter(|(g, k)| **k == Keep::Design && **g > 0.0);
        let most = design().fold(0.0f64, |m, (&g, _)| m.max(g));
        let least = design().fold(most, |m, (&g, _)| m.min(g));
        // at the lowest price every cell that gains goes up by the limit, at the highest every one goes down
        let (mut low, mut high) = ((least * 1e-7).ln(), (most * 1e7).ln());
        let mut best = at((0.5 * (low + high)).exp());
        for _ in 0..60 {
            let middle = 0.5 * (low + high);
            best = at(middle.exp());
            if (best.1 - self.volume).abs() <= 1e-6 * self.volume {
                break;
            }
            if best.1 > self.volume {
                low = middle;
            } else {
                high = middle;
            }
        }
        best
    }

    /// The part at the end, solved once more for each case, beside the part without its skin and the full block.
    pub fn finish(&self, state: &State) -> Result<Outcome> {
        let stage = self.options.stage(state.round.saturating_sub(1));
        let densities = self.densities(&state.x, stage.sharpness);
        let compliances = |rho: &[f64]| -> Result<Vec<f64>> {
            let stiffness = self.stiffness(rho, stage.penalty)?;
            let pairs = self.problem.cases.iter().zip(&state.displacements);
            pairs
                .map(|(case, u)| {
                    let mut u = u.clone();
                    stiffness.solve(&case.force, &mut u, LAST_TOLERANCE)?;
                    Ok(dot(&case.force, &u))
                })
                .collect()
        };
        let energy = |heat: &HeatCells, rho: &[f64]| -> Result<f64> {
            let mut v = state.displacements[self.problem.cases.len()].clone();
            let stiffness = self.stiffness(rho, stage.penalty)?;
            let factor = self.factors(rho, stage.penalty);
            Ok(self.heat_energy(heat, &stiffness, &factor, &mut v, LAST_TOLERANCE)?.0)
        };
        let heat = |heat: &HeatCells| -> Result<HeatEnergy> {
            Ok(HeatEnergy {
                part: energy(heat, &densities.part)?,
                thin: energy(heat, &densities.thin)?,
                block: energy(heat, &vec![1.0; self.problem.keep.len()])?,
            })
        };
        let heat = self.heat.as_ref().map(heat).transpose()?;
        let keep = &self.problem.keep;
        let count = |what: Keep| keep.iter().filter(|&&k| k == what).count() as f64;
        let half: f64 = densities.part.iter().map(|r| 4.0 * r * (1.0 - r)).sum();
        Ok(Outcome {
            part: compliances(&densities.part)?,
            thin: compliances(&densities.thin)?,
            block: compliances(&vec![1.0; keep.len()])?,
            volume_share: densities.part.iter().sum::<f64>() / (keep.len() as f64 - count(Keep::Empty)),
            connected: self.connected(&densities.part),
            half_density: half / count(Keep::Design),
            moulded: (self.mould.as_ref()).map(|m| m.left(&self.problem.grid, &densities.part)),
            heat,
            densities,
        })
    }

    /// For each case whether all its loaded nodes are on pieces of the part that cannot move.
    fn connected(&self, part: &[f64]) -> Vec<bool> {
        let g = &self.problem.grid;
        let mut firm = vec![false; part.len()];
        for piece in pieces(g, part.iter().map(|&r| r < 0.5).collect()) {
            if holds(&self.problem, &piece) {
                piece.into_iter().for_each(|c| firm[c] = true);
            }
        }
        let carried = |case: &LoadCase| {
            let loaded = |node: usize| case.force[3 * node..3 * node + 3].iter().any(|&f| f != 0.0);
            let mut nodes = (0..g.nodes()).filter(|&node| loaded(node));
            nodes.all(|node| g.cells_of(node).any(|(c, _)| firm[c]))
        };
        self.problem.cases.iter().map(carried).collect()
    }

    /// The bytes that a run holds at most: the solver, the filter, the fields of the cells and the displacements.
    pub fn bytes(&self) -> Result<usize> {
        let stiffness = self.stiffness(&vec![1.0; self.problem.keep.len()], 1.0)?;
        let per_case = 2 * 8 * self.problem.held.len();
        // the field before the step, the sweeps, and their slopes with the shares
        let mould = if self.mould.is_some() { 8 * 8 } else { 0 };
        Ok(stiffness.bytes()
            + self.filter.bytes()
            + self.early.bytes()
            + (12 * 8 + mould) * self.problem.keep.len()
            + self.solves() * per_case)
    }

    /// The seconds that the rounds left after `state` will take, from the time of one cycle and one filtering here.
    pub fn expected_seconds(&self, state: &State) -> Result<f64> {
        let clock = Instant::now();
        let densities = self.densities(&state.x, 1.0);
        let filtered = clock.elapsed().as_secs_f64();
        let stiffness = self.stiffness(&densities.thin, 3.0)?;
        let set_up = clock.elapsed().as_secs_f64() - filtered;
        let clock = Instant::now();
        let cycles = 2;
        for case in self.problem.cases.iter().cycle().take(cycles) {
            let z = stiffness.cycle(&case.force);
            stiffness.apply(&z);
        }
        let cycle = clock.elapsed().as_secs_f64() / cycles as f64;
        let solves = EXPECTED_ITERATIONS * cycle * self.solves() as f64;
        // about 27 filterings: the densities, the two slopes and the search of the price
        let left = self.options.rounds.saturating_sub(state.round) as f64;
        Ok(left * (solves + set_up + 27.0 * filtered) + 6.0 * solves)
    }
}

/// For each cell the sides of the block (a bit for each: xmin, xmax, ymin, ymax, zmin, zmax) beyond which the part goes on:
/// those with a cell face within `radius` that is held along its normal (D6). And the nodes of such faces on the sides that
/// are held in part only, which are feet and no clamped ends or planes of symmetry (D17).
fn open_sides(g: &Grid, held: &[bool], radius: f64) -> (Vec<u8>, Vec<usize>) {
    let mut open = vec![0u8; g.cells()];
    let mut feet = Vec::new();
    for side in 0..6 {
        let (axis, high) = (side / 2, side % 2);
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        let corners = |f: usize| {
            let mut at = [0; 3];
            (at[axis], at[a], at[b]) = (high * (g.n[axis] - 1), f % g.n[a], f / g.n[a]);
            let nodes = g.nodes_of(g.cell_index(at));
            (0..8)
                .filter(move |&k| Grid::CORNERS[k][axis] == high)
                .map(move |k| nodes[k])
        };
        let faces: Vec<bool> = (0..g.n[a] * g.n[b])
            .map(|f| corners(f).all(|node| held[3 * node + axis]))
            .collect();
        if !faces.contains(&true) {
            continue;
        }
        if faces.contains(&false) {
            feet.extend((0..faces.len()).filter(|&f| faces[f]).flat_map(corners));
        }
        let reach = |a: usize| (radius / g.cell[a]).ceil() as usize;
        open.par_iter_mut().enumerate().for_each(|(c, open)| {
            let at = g.at(c);
            let layer = if high == 1 { g.n[axis] - 1 - at[axis] } else { at[axis] };
            let depth = (layer as f64 + 0.5) * g.cell[axis];
            let left = radius * radius - depth * depth;
            let near = |i: usize, j: usize| {
                let d = [
                    i.abs_diff(at[a]) as f64 * g.cell[a],
                    j.abs_diff(at[b]) as f64 * g.cell[b],
                ];
                d[0] * d[0] + d[1] * d[1] <= left
            };
            let range = |a: usize| at[a].saturating_sub(reach(a))..(at[a] + reach(a) + 1).min(g.n[a]);
            if left > 0.0 && range(b).any(|j| range(a).any(|i| faces[i + g.n[a] * j] && near(i, j))) {
                *open |= 1 << side;
            }
        });
    }
    feet.sort_unstable();
    feet.dedup();
    (open, feet)
}

/// Refuses a block with a piece that can move: cells that hang together by their faces must hold all six rigid motions.
fn held_together(problem: &Problem) -> Result<()> {
    let g = &problem.grid;
    let empty = problem.keep.iter().map(|&k| k == Keep::Empty).collect();
    for piece in pieces(g, empty) {
        if !holds(problem, &piece) {
            return Err(failed(format!(
                "the piece of the block at {:?} ({} cells) can move: nothing holds it, or not in every direction",
                g.centre(piece[0]),
                piece.len()
            )));
        }
    }
    Ok(())
}

/// The pieces of cells that hang together by their faces, without those that are true in `seen`.
fn pieces(g: &Grid, mut seen: Vec<bool>) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for first in 0..seen.len() {
        if std::mem::replace(&mut seen[first], true) {
            continue;
        }
        let mut piece = vec![first];
        let mut next = 0;
        while next < piece.len() {
            let at = g.at(piece[next]);
            next += 1;
            for axis in 0..3 {
                for up in [false, true] {
                    let mut to = at;
                    if up {
                        to[axis] += 1;
                    } else if at[axis] == 0 {
                        continue;
                    } else {
                        to[axis] -= 1;
                    }
                    if to[axis] < g.n[axis] {
                        let c = g.cell_index(to);
                        if !std::mem::replace(&mut seen[c], true) {
                            piece.push(c);
                        }
                    }
                }
            }
        }
        out.push(piece);
    }
    out
}

/// Whether the held components at the nodes of `piece` stop all six rigid motions.
fn holds(problem: &Problem, piece: &[usize]) -> bool {
    let g = &problem.grid;
    let size = (0..3).map(|a| g.n[a] as f64 * g.cell[a]).fold(0.0, f64::max);
    let base = g.centre(piece[0]);
    let mut gram = [[0.0; 6]; 6];
    let mut seen = vec![false; g.nodes()];
    for node in piece.iter().flat_map(|&c| g.nodes_of(c)) {
        if std::mem::replace(&mut seen[node], true) {
            continue;
        }
        let p = g.node_place(node);
        let r = [0, 1, 2].map(|a| (p[a] - base[a]) / size);
        // the rows of u = a + w x r
        let rows = [
            [1.0, 0.0, 0.0, 0.0, r[2], -r[1]],
            [0.0, 1.0, 0.0, -r[2], 0.0, r[0]],
            [0.0, 0.0, 1.0, r[1], -r[0], 0.0],
        ];
        for (d, row) in rows.iter().enumerate() {
            if problem.held[3 * node + d] {
                for i in 0..6 {
                    for j in 0..6 {
                        gram[i][j] += row[i] * row[j];
                    }
                }
            }
        }
    }
    // elimination with the largest pivot; a small one is a free motion
    let largest = (0..6).map(|i| gram[i][i]).fold(0.0, f64::max);
    let mut left: Vec<usize> = (0..6).collect();
    while let Some(at) = (0..left.len()).max_by(|&a, &b| gram[left[a]][left[a]].total_cmp(&gram[left[b]][left[b]])) {
        let k = left.swap_remove(at);
        if gram[k][k] <= 1e-9 * largest {
            return false;
        }
        for &i in &left {
            let share = gram[i][k] / gram[k][k];
            for &j in &left {
                gram[i][j] -= share * gram[k][j];
            }
        }
    }
    true
}

/// The force on each of `nodes` that gives together the force `force` and the moment `moment` about `at`, or about the mean
/// of the nodes: `F / N + w x (x - c)` (ADR 1745 D2).
pub fn spread_force(places: &[Vec3], force: Vec3, at: Option<Vec3>, moment: Vec3) -> Result<Vec<Vec3>> {
    if places.is_empty() {
        return Err(failed("a force needs a node"));
    }
    let n = places.len() as f64;
    let mut mean = [0.0; 3];
    places.iter().for_each(|p| (0..3).for_each(|a| mean[a] += p[a] / n));
    let own = cross(sub(at.unwrap_or(mean), mean), force);
    let about = [0, 1, 2].map(|a| moment[a] + own[a]);
    let mut turn = [0.0; 3];
    if about.iter().any(|&m| m != 0.0) {
        // sum of r x (w x r) = (sum r^2 I - r r^T) w
        let mut a = [[0.0; 3]; 3];
        for p in places {
            let r = sub(*p, mean);
            let square: f64 = r.iter().map(|v| v * v).sum();
            for i in 0..3 {
                for j in 0..3 {
                    a[i][j] += if i == j { square } else { 0.0 } - r[i] * r[j];
                }
            }
        }
        let minor = |i: usize, j: usize| {
            let (r, s, t, u) = ((i + 1) % 3, (i + 2) % 3, (j + 1) % 3, (j + 2) % 3);
            a[r][t] * a[s][u] - a[r][u] * a[s][t]
        };
        let det: f64 = (0..3).map(|j| a[0][j] * minor(0, j)).sum();
        let trace = a[0][0] + a[1][1] + a[2][2];
        if det <= 1e-9 * trace.powi(3) {
            return Err(failed(
                "a force beside the middle of its nodes, or a moment, needs nodes that do not lie on one line",
            ));
        }
        for i in 0..3 {
            turn[i] = (0..3).map(|j| minor(j, i) * about[j]).sum::<f64>() / det;
        }
    }
    Ok(places
        .iter()
        .map(|p| {
            let t = cross(turn, sub(*p, mean));
            [0, 1, 2].map(|a| force[a] / n + t[a])
        })
        .collect())
}
