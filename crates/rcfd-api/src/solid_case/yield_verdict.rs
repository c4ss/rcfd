//! F-1759 (ADR 1815): what the cycles of a case with `[yielding]` say: where the metal still yields, how much of it, and apart
//! from that what yields at the cut faces of a `[cut_out]`, whose displacements come from an elastic run.

use super::*;
use rcfd_fem::contact::yielding::Yielded;
use std::collections::BTreeSet;

/// A cycle that adds at most this share of the strain at first yield has settled (ADR 1794 D8).
const SETTLED: f64 = 1e-3;
/// A cycle that adds at least this share of what the cycle before did goes on yielding (ADR 1794 D8).
const GOES_ON: f64 = 0.9;
/// So many layers of cells from a cut face are judged apart (ADR 1815 D2, row N).
const LAYERS: usize = 3;
/// The report tells for so many layers what would still yield beyond them.
const LAYERS_TOLD: usize = 5;
/// Above this share of the volume that can yield in the region at the cut the verdict speaks for little (ADR 1815 D4).
const SPEAKS_FOR_LITTLE: f64 = 0.5;

/// What the verdict goes by.
pub(super) struct Judged<'a> {
    pub mesh: &'a SolidMesh,
    pub yielded: &'a Yielded,
    /// For each point the name of its material and its strain at first yield; `None` for a material that is not asked for.
    pub law: &'a dyn Fn(usize) -> Option<(&'a str, f64)>,
    /// For each cycle what it added at each point.
    pub cycles: &'a [Vec<f64>],
    /// The nodes of the cut faces.
    pub cut: Option<&'a BTreeSet<usize>>,
}

/// The layer of each cell, 1 with a node of `from`, 2 with a node of a cell of layer 1, and so on to `most`; 0 beyond.
fn layers(mesh: &SolidMesh, from: &BTreeSet<usize>, most: usize) -> Vec<usize> {
    let mut reached = vec![false; mesh.nodes().len()];
    from.iter().for_each(|&n| reached[n] = true);
    let mut out = vec![0; mesh.n_elements()];
    for layer in 1..=most {
        let new: Vec<usize> = (0..out.len())
            .filter(|&e| out[e] == 0 && mesh.element_nodes(e).iter().any(|&n| reached[n]))
            .collect();
        for e in new {
            out[e] = layer;
            mesh.element_nodes(e).iter().for_each(|&n| reached[n] = true);
        }
    }
    out
}

impl Judged<'_> {
    /// The point of `of` whose strain in `added` is largest over that at first yield, with this ratio; `None` if nothing was added.
    fn worst(&self, added: &[f64], of: &dyn Fn(usize) -> bool) -> Option<(usize, f64)> {
        let over = |q: usize| (self.law)(q).map_or(0.0, |l| added[q] / l.1);
        let all = (0..added.len()).filter(|&q| of(q)).map(|q| (q, over(q)));
        all.filter(|x| x.1 > 0.0).reduce(|m, x| if x.1 > m.1 { x } else { m })
    }

    /// The place of the point `q`, for the report.
    fn place(&self, q: usize, added: f64, over: f64) -> Value {
        let (m, e, x) = (self.mesh, self.yielded.cells[q], self.yielded.positions[q]);
        // ADR 1843: of a half section the place and the node in the section
        let half = m.half_section();
        let x = half.map_or(x, |h| h.place(x));
        let nodes = m.element_nodes(e);
        let off = |n: usize| (0..3).map(|k| (m.nodes()[n][k] - x[k]).powi(2)).sum::<f64>();
        let node = nodes.iter().copied().min_by(|&a, &b| off(a).total_cmp(&off(b)));
        let node = node.map(|n| half.map_or(n, |h| h.source(n)));
        let has = |s: &&str| m.element_set(s).is_some_and(|v| v.contains(&e));
        let touches = |s: &&str| {
            m.surface_set_nodes(s)
                .is_ok_and(|v| v.iter().any(|n| nodes.contains(n)))
        };
        json!({
            "added_plastic_strain": added,
            "over_strain_at_first_yield": over,
            "at": x,
            "element": e,
            "node": node,
            "material": (self.law)(q).map(|l| l.0),
            "element_sets": m.element_set_names().filter(has).collect::<Vec<_>>(),
            "surface_sets": m.surface_set_names().filter(touches).collect::<Vec<_>>(),
        })
    }

    /// The place of the largest and the volume that still yields, for each cycle, and the verdict, over the points of `of`.
    fn region(&self, of: &dyn Fn(usize) -> bool) -> (Vec<Value>, &'static str) {
        let (mut told, mut grown) = (Vec::new(), Vec::new());
        let whole = self.mesh.half_section().map_or(1.0, |h| h.factor());
        for added in self.cycles {
            let worst = self.worst(added, of);
            let goes_on = |q: &usize| of(*q) && (self.law)(*q).is_some_and(|l| added[*q] > SETTLED * l.1);
            // an empty sum is -0.0
            let volume = (0..added.len())
                .filter(goes_on)
                .map(|q| whole * self.yielded.volumes[q])
                .sum::<f64>()
                + 0.0;
            told.push(json!({
                "largest": worst.map(|(q, over)| self.place(q, added[q], over)),
                "volume_still_yielding": volume,
            }));
            grown.push(worst.map_or(0.0, |w| w.1));
        }
        (told, verdict(&grown))
    }

    /// Writes the cycles and the verdict into `entry`, the one of the report; returns the warnings.
    pub fn tell(&self, entry: &mut Value) -> Vec<String> {
        let layer = self.cut.map(|c| layers(self.mesh, c, LAYERS_TOLD));
        let beyond = |q: usize, n: usize| {
            layer.as_ref().is_none_or(|l| {
                let own = l[self.yielded.cells[q]];
                own == 0 || own > n
            })
        };
        let (rest, verdict) = self.region(&|q| beyond(q, LAYERS));
        let whole = self.cycles.iter().zip(rest).map(|(added, mut told)| {
            told["added_plastic_strain"] = json!(added.iter().copied().fold(0.0, f64::max));
            told["over_strain_at_first_yield"] = json!(self.worst(added, &|_| true).map_or(0.0, |w| w.1));
            told
        });
        entry["cycles"] = whole.collect();
        entry["verdict"] = json!(verdict);
        if layer.is_none() {
            return Vec::new();
        }
        let (cycles, at_cut) = self.region(&|q| !beyond(q, LAYERS));
        let can = |q: &usize| (self.law)(*q).is_some();
        let volume = |of: &dyn Fn(usize) -> bool| -> f64 {
            let points = (0..self.yielded.volumes.len()).filter(can).filter(|&q| of(q));
            points.map(|q| self.yielded.volumes[q]).sum()
        };
        let share = volume(&|q| !beyond(q, LAYERS)) / volume(&|_| true);
        let last = self.cycles.last().map_or(&[][..], Vec::as_slice);
        let further = |n: usize| self.worst(last, &|q| beyond(q, n)).map_or(0.0, |w| w.1);
        let mut warnings = Vec::new();
        if at_cut != "settled" {
            let end = cycles.last().map_or(Value::Null, |c| c["largest"].clone());
            let at: Vec<String> = floats(&end, "at").iter().map(|x| format!("{x:.6}")).collect();
            warnings.push(format!(
                "yielding: metal still yields at the cut, most at ({}) m, element {}; the verdict leaves out the {LAYERS} \
                 layers of cells there, since the displacements of the cut come from an elastic run: cut further away",
                at.join(", "),
                end["element"]
            ));
        }
        if share > SPEAKS_FOR_LITTLE {
            warnings.push(format!(
                "yielding: the verdict leaves out {:.0} % of the metal that can yield, which lies at the cut: cut further away",
                100.0 * share
            ));
        }
        entry["at_cut"] = json!({
            "verdict": at_cut,
            "layers": LAYERS,
            "share_of_volume": share,
            "cycles": cycles,
            "over_strain_at_first_yield_beyond_layers": (1..=LAYERS_TOLD).map(further).collect::<Vec<_>>(),
        });
        warnings
    }
}

/// The verdict on what the cycles added, over the strain at first yield (ADR 1794 D8).
fn verdict(grown: &[f64]) -> &'static str {
    match grown {
        [.., x] if *x <= SETTLED => "settled",
        [_, .., before, x] if *x >= GOES_ON * before => "yields_in_every_cycle",
        _ => "not_settled_yet",
    }
}
