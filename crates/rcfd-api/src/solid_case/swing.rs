//! F-1826 (ADR 1882): how much the swing between the states of a cycle and how much their mean changed in a pass.

use super::last_pass::{missing, Stress};
use super::*;
use rcfd_fem::recover::von_mises;

/// The changes of the swing, of the mean and of the sum of the normal stresses of the mean in a pass, as shares of the largest
/// swing of the place; `None` for a pass that did not look at it.
pub(super) type Row = Option<[f64; 3]>;

/// What changed in a pass in the whole model or in a set; stresses in Pa.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Moved {
    /// The change of the swing, by its tensor, over every pair of states (D1).
    swing: f64,
    /// The two states and the node where it is.
    at: Option<([usize; 2], usize)>,
    /// The nodes whose swing changes by more than the tolerance, and all nodes of the place.
    above: usize,
    nodes: usize,
    /// The change of the mean of a pair (D2): the von Mises stress, and that of the sum of the normal stresses.
    mean: f64,
    sum: f64,
    /// The swing that the changes are held against.
    pub(super) of: f64,
}

/// A place: its nodes, all without a list, the swing it is held against, and the change of a node that counts.
pub(super) struct Place<'a> {
    pub(super) within: Option<&'a [bool]>,
    pub(super) swing: f64,
    pub(super) least: f64,
}

/// What changed at `of` from the states `before` to those `now`, whose entry `p` belongs to the node `node[p]`.
pub(super) fn moved(before: &[&Stress], now: &[&Stress], node: &[usize], of: &[Place]) -> Vec<Moved> {
    let size = node.iter().max().map_or(0, |n| n + 1);
    let (mut there, mut nodal) = (vec![false; size], vec![0.0f64; size]);
    node.iter().for_each(|&n| there[n] = true);
    let mut all: Vec<Moved> = of
        .iter()
        .map(|p| Moved {
            of: p.swing,
            ..Moved::default()
        })
        .collect();
    for i in 0..now.len() {
        for j in 0..i {
            for (p, &n) in node.iter().enumerate() {
                let pair =
                    |s: &[&Stress], sign: f64| -> [f64; 6] { std::array::from_fn(|c| s[i][p][c] + sign * s[j][p][c]) };
                let change = |sign: f64, by: f64| -> [f64; 6] {
                    let (a, b) = (pair(now, sign), pair(before, sign));
                    std::array::from_fn(|c| by * (a[c] - b[c]))
                };
                let (swing, mean) = (von_mises(&change(-1.0, 1.0)), change(1.0, 0.5));
                let (size, sum) = (von_mises(&mean), (mean[0] + mean[1] + mean[2]).abs());
                nodal[n] = nodal[n].max(swing);
                for (m, _) in all.iter_mut().zip(of).filter(|(_, p)| p.within.is_none_or(|w| w[n])) {
                    if swing > m.swing {
                        (m.swing, m.at) = (swing, Some(([j, i], n)));
                    }
                    m.mean = m.mean.max(size);
                    m.sum = m.sum.max(sum);
                }
            }
        }
    }
    for (m, p) in all.iter_mut().zip(of) {
        let inside = (0..size).filter(|&n| there[n] && p.within.is_none_or(|w| w[n]));
        (m.nodes, m.above) = inside.fold((0, 0), |(all, above), n| {
            (all + 1, above + usize::from(nodal[n] > p.least))
        });
    }
    all
}

/// The changes `k` of the passes at the end of `rows` that looked, without a gap.
pub(super) fn trail(rows: &[Row], k: usize) -> Vec<f64> {
    let from = rows.iter().rposition(Option::is_none).map_or(0, |n| n + 1);
    rows[from..].iter().flatten().map(|r| r[k]).collect()
}

impl Moved {
    pub(super) fn row(&self) -> [f64; 3] {
        [self.swing, self.mean, self.sum].map(|s| if s == 0.0 { 0.0 } else { s / self.of })
    }

    /// The entries `swing` and `mean` of a pass whose row is the last of `rows`, in a cycle of at most `max` passes.
    pub(super) fn entries(&self, rows: &[Row], max: usize, names: &[&str], mesh: &SolidMesh) -> [Value; 2] {
        let ([swing, mean, sum], rest) = (self.row(), |k| missing(&trail(rows, k), max));
        let mut s = json!({
            "change": swing, "stress": self.swing, "nodes_above": self.above, "nodes": self.nodes,
            "share_above": self.above as f64 / self.nodes.max(1) as f64, "missing": rest(0),
        });
        if let Some(([a, b], n)) = self.at {
            s["states"] = json!([names[a], names[b]]);
            s["node"] = json!(n);
            s["position"] = json!(mesh.nodes()[n]);
        }
        let m = json!({
            "change": mean, "stress": self.mean, "missing": rest(1),
            "change_of_sum": sum, "stress_of_sum": self.sum, "missing_of_sum": rest(2),
        });
        [s, m]
    }

    /// The same for the line of the pass.
    pub(super) fn line(&self, rows: &[Row], max: usize, names: &[&str]) -> String {
        let ([swing, mean, sum], rest) = (self.row(), |k| missing(&trail(rows, k), max));
        let mut t = format!("the swing between two states changes by {swing:.3e}");
        if let Some(([a, b], n)) = self.at {
            t += &format!(", most between '{}' and '{}' at node {n}", names[a], names[b]);
        }
        t += &format!(", at {} of {} nodes by more than the tolerance", self.above, self.nodes);
        if let Some(r) = rest(0) {
            t += &format!(", about {r:.1e} missing");
        }
        t += &format!("; their mean by {mean:.3e} and the sum of its normal stresses by {sum:.3e}");
        if let (Some(m), Some(s)) = (rest(1), rest(2)) {
            t += &format!(", about {m:.1e} and {s:.1e} missing");
        }
        t
    }

    /// The warning of a cycle whose swing judged at the place `at` that it repeats (D5).
    pub(super) fn of_the_mean(&self, rows: &[Row], max: usize, at: &str) -> String {
        let ([_, mean, sum], rest) = (self.row(), |k| missing(&trail(rows, k), max));
        let left = match (rest(1), rest(2)) {
            (Some(m), Some(s)) => format!("about {m:.1e} and {s:.1e} are still missing (an estimate)"),
            _ => "what is still missing could not be estimated (too few passes: the estimate needs four)".to_string(),
        };
        format!(
            "contact_solver.repeat_on: the swing between the states judged{at} that the cycle repeats, not the states themselves. In \
             the last pass the mean of two states still changed by {mean:.3e} of the largest swing ({:.3e} Pa) and the sum of its \
             normal stresses by {sum:.3e} ({:.3e} Pa); {left}. A life with a mean-stress correction reads that mean, and so does every \
             check of a single state",
            self.mean, self.sum
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Place = Place {
        within: None,
        swing: 1.0,
        least: 0.5,
    };

    fn change(before: &[Stress], now: &[Stress]) -> Moved {
        let node: Vec<usize> = (0..now[0].len()).collect();
        moved(
            &before.iter().collect::<Vec<_>>(),
            &now.iter().collect::<Vec<_>>(),
            &node,
            &[ALL],
        )
        .remove(0)
    }

    /// Check C of ADR 1882: a swing that turns and keeps its size has changed, and a pressure on all states moves the mean alone.
    #[test]
    fn c_a_swing_that_turns_and_a_mean_that_drifts() {
        let pulled = |x: f64, y: f64| -> Stress { vec![[x, y, 0.0, 0.0, 0.0, 0.0]] };
        let (zero, a) = (pulled(0.0, 0.0), pulled(64.0, 0.0));
        let m = change(
            &[zero.clone(), zero.clone(), a.clone()],
            &[zero.clone(), zero.clone(), pulled(0.0, 64.0)],
        );
        let want = 64.0 * 3f64.sqrt();
        println!("C turned: {m:?}, by hand {want}");
        assert!((m.swing / want - 1.0).abs() <= 1e-12 && m.sum == 0.0);
        let pressed = |s: &Stress| -> Stress {
            s.iter()
                .map(|t| [t[0] + 8.0, t[1] + 8.0, t[2] + 8.0, t[3], t[4], t[5]])
                .collect()
        };
        let m = change(
            &[zero.clone(), a.clone(), a.clone()],
            &[pressed(&zero), pressed(&a), pressed(&a)],
        );
        println!("C pressed: {m:?}");
        assert_eq!((m.swing, m.mean, m.sum, m.at), (0.0, 0.0, 24.0, None));
    }

    /// Check D: half the change of the swing is never below the change of the amplitude of any pair.
    #[test]
    fn d_no_pair_changes_its_amplitude_by_more() {
        let mut seed = 1u64;
        let mut next = || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let mut closest = 0.0f64;
        for _ in 0..1000 {
            let mut three = || -> Vec<Stress> { (0..3).map(|_| vec![std::array::from_fn(|_| next())]).collect() };
            let (before, now) = (three(), three());
            let half = 0.5 * change(&before, &now).swing;
            let amplitude =
                |s: &[Stress], i: usize, j: usize| 0.5 * von_mises(&std::array::from_fn(|c| s[i][0][c] - s[j][0][c]));
            for (i, j) in [(1, 0), (2, 0), (2, 1)] {
                let by = (amplitude(&now, i, j) - amplitude(&before, i, j)).abs();
                closest = closest.max(by / half);
                assert!(by <= half * (1.0 + 1e-12), "D: {by} above {half}");
            }
        }
        println!("D the nearest is {closest:.4} of the bound");
    }

    /// The rows after a gap count alone, as after a file without them (D7).
    #[test]
    fn h_a_gap_starts_the_row_anew() {
        let row = |x: f64| Some([x, 2.0 * x, 3.0 * x]);
        assert_eq!(trail(&[row(1.0), None, row(3.0), row(4.0)], 1), [6.0, 8.0]);
        assert_eq!(trail(&[row(1.0), row(2.0)], 2), [3.0, 6.0]);
        assert!(trail(&[row(1.0), None], 0).is_empty());
    }
}
