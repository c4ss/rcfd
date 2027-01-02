//! What a change of mesh keeps on each side of a gap that shuts or opens (F-1509, ADR 1673 amendment 5).

use super::MeshChange;
use rcfd_core::{Error, Result};
use rcfd_mesh::overlap::{Gap, Overlap, Spaces};
use rcfd_mesh::Mesh;

/// Part by which the uniform pressures of two spaces that join may differ.
const LEVEL_DIFFERENCE: f64 = 0.01;

/// The spaces of the two meshes and what passes between them.
#[derive(Debug, Clone)]
pub(super) struct Sides {
    old: Spaces,
    new: Spaces,
    /// Of every side the space of the mesh without the gap; that is the new mesh unless a gap opens.
    side_of_new: Vec<usize>,
    /// Of every old cell outside the gap its volumes by side.
    of_old: Vec<Vec<(usize, f64)>>,
    /// Volume of every new cell that the old mesh fills.
    room: Vec<f64>,
    /// Volume that comes from the old space `o` to the new space `n`, as `[n][o]`.
    passes: Vec<Vec<f64>>,
}

impl Sides {
    pub(super) fn new(a: &Mesh, b: &Mesh, old: Spaces, new: Spaces, overlap: &Overlap, gap: Option<&Gap>) -> Sides {
        let opens = gap.is_some_and(|g| g.opens);
        // a new cell belongs to the side from which most of it comes
        let side_of_new: Vec<usize> = (0..b.n_cells())
            .map(|c| {
                if !opens {
                    return new.of[c];
                }
                let most = overlap.parts[c].iter().max_by(|p, q| p.volume.total_cmp(&q.volume));
                most.map_or(usize::MAX, |p| old.of[p.old])
            })
            .collect();
        let mut of_old: Vec<Vec<(usize, f64)>> = vec![Vec::new(); a.n_cells()];
        let mut passes = vec![vec![0.0; old.count()]; new.count()];
        for (c, list) in overlap.parts.iter().enumerate() {
            for p in list {
                let kept = a.cell_volumes()[p.old] - overlap.left_out.get(p.old).copied().unwrap_or(0.0);
                let v = kept / overlap.covered[p.old] * p.volume;
                let side = if opens { old.of[p.old] } else { new.of[c] };
                match of_old[p.old].iter_mut().find(|(s, _)| *s == side) {
                    Some((_, sum)) => *sum += v,
                    None => of_old[p.old].push((side, v)),
                }
                passes[new.of[c]][old.of[p.old]] += v;
            }
        }
        if let Some(g) = gap.filter(|g| !g.opens) {
            for side in &g.sides {
                for &(c, v) in &side.cells {
                    passes[side.space][old.of[c]] += v;
                }
            }
        }
        // an old cell that round walls leave uncovered counts where its neighbours do
        let left_out = |c: usize| overlap.left_out.get(c).copied().unwrap_or(0.0);
        for c in 0..a.n_cells() {
            let rest = a.cell_volumes()[c] - left_out(c);
            if of_old[c].is_empty() && left_out(c) == 0.0 {
                let near = a
                    .cell_neighbours(c)
                    .into_iter()
                    .find_map(|d| of_old[d].first().map(|x| x.0));
                if let Some(side) = near {
                    of_old[c].push((side, rest));
                }
            }
        }
        let mut room = b.cell_volumes().to_vec();
        if let Some(g) = gap.filter(|g| g.opens) {
            room.iter_mut().zip(&g.volume).for_each(|(r, v)| *r -= v);
        }
        Sides {
            old,
            new,
            side_of_new,
            of_old,
            room,
            passes,
        }
    }

    /// Where round walls differ, each side for itself: a uniform density takes the step of the volume, and what is then
    /// lacking of the total is spread evenly, or in proportion to the values.
    pub(super) fn even_out(&self, q: &[f64], r: &mut [f64], in_proportion: bool) {
        let n = self.old.count().max(self.new.count());
        let (mut held, mut total) = (vec![0.0; n], vec![0.0; n]);
        for (list, q) in self.of_old.iter().zip(q) {
            for &(s, v) in list {
                held[s] += v;
                total[s] += q * v;
            }
        }
        for s in 0..n {
            let cells: Vec<usize> = (0..r.len()).filter(|&c| self.side_of_new[c] == s).collect();
            let room: f64 = cells.iter().map(|&c| self.room[c]).sum();
            if room <= 0.0 {
                continue;
            }
            cells.iter().for_each(|&c| r[c] *= held[s] / room);
            let now: f64 = cells.iter().map(|&c| r[c] * self.room[c]).sum();
            if in_proportion && now > 0.0 {
                cells.iter().for_each(|&c| r[c] *= total[s] / now);
            } else {
                cells.iter().for_each(|&c| r[c] += (total[s] - now) / room);
            }
        }
    }
}

/// `r`, the old amount in every new cell over its volume, becomes the amount over the part of the cell that was there.
pub(super) fn of_filled_part(gap: &Gap, volume: &[f64], r: &mut [f64]) {
    for ((r, g), v) in r.iter_mut().zip(&gap.volume).zip(volume) {
        if *g > 0.0 {
            // a cell that is new as a whole holds nothing
            *r = if v - g > 1e-9 * v { *r * v / (v - g) } else { 0.0 };
        }
    }
}

/// Shuts: the amount that every old cell of the gap holds goes evenly to the cells near its mouth. Opens: these cells and the
/// new ones share what the former held; `r` is read as the density of the part that was there and becomes that of the cell.
pub(super) fn hand_over(gap: &Gap, volume: &[f64], q: &[f64], r: &mut [f64]) {
    for side in gap.sides.iter().filter(|s| s.volume > 0.0) {
        let near: f64 = side.near.iter().map(|&c| volume[c]).sum();
        if !gap.opens {
            let held: f64 = side.cells.iter().map(|&(c, v)| q[c] * v).sum();
            side.near.iter().for_each(|&c| r[c] += held / near);
            continue;
        }
        let there = |&(c, g): &(usize, f64)| volume[c] - g;
        let room = near + side.cells.iter().map(there).sum::<f64>();
        let held = side.near.iter().map(|&c| r[c] * volume[c]).sum::<f64>()
            + side.cells.iter().map(|x| r[x.0] * there(x)).sum::<f64>();
        let thinner = room / (room + side.volume);
        let mean = held / (room + side.volume);
        side.near.iter().for_each(|&c| r[c] *= thinner);
        for x in &side.cells {
            r[x.0] = (r[x.0] * thinner * there(x) + mean * x.1) / volume[x.0];
        }
    }
}

/// Gives a mean, such as a pressure, back the factor by which [`hand_over`] thinned it.
pub(super) fn undo_thinning(gap: &Gap, volume: &[f64], r: &mut [f64]) {
    for side in gap.sides.iter().filter(|s| s.volume > 0.0) {
        let there: f64 = side.cells.iter().map(|&(c, g)| volume[c] - g).sum();
        let room = there + side.near.iter().map(|&c| volume[c]).sum::<f64>();
        let factor = (room + side.volume) / room;
        let cells = side.near.iter().copied().chain(side.cells.iter().map(|x| x.0));
        cells.for_each(|c| r[c] *= factor);
    }
}

impl MeshChange {
    /// The uniform pressure of every space of the new mesh from those of the old one, `p`: `P V` is kept, but a space that is
    /// not `closed` keeps its given pressure, also for the one that joins it. Refused: spaces that join with pressures more
    /// than 1 percent apart.
    pub(crate) fn uniform_pressure(&self, p: &[f64], closed: &[bool]) -> Result<Vec<f64>> {
        let Some(sides) = &self.sides else {
            let ratio = if closed[0] {
                self.old.mesh.total_volume() / self.new.mesh.total_volume()
            } else {
                1.0
            };
            return Ok(vec![p[0] * ratio]);
        };
        let join = |(passes, volume): (&Vec<f64>, &f64)| {
            let from: Vec<usize> = (0..p.len()).filter(|&o| passes[o] > 1e-9 * volume).collect();
            let (lo, hi) = from
                .iter()
                .fold((f64::INFINITY, 0.0f64), |(l, h), &o| (l.min(p[o]), h.max(p[o])));
            if hi - lo > LEVEL_DIFFERENCE * hi {
                return Err(Error::Numerical(format!(
                    "two spaces of {lo:.4e} Pa and {hi:.4e} Pa join, and the low-Mach mode has one uniform pressure for both, \
                     which may differ by 1 percent before: use the compressible mode (fluid.mode = \"compressible\")"
                )));
            }
            if let Some(&open) = from.iter().find(|&&o| !closed[o]) {
                return Ok(p[open]);
            }
            Ok(from.iter().map(|&o| p[o] * passes[o]).sum::<f64>() / volume)
        };
        sides.passes.iter().zip(&sides.new.volume).map(join).collect()
    }
}
