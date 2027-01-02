//! What the watches over carried quantities share (F-1796, ADR 1852 D8; F-1797, ADR 1853): the numbers of the rule, the largest change
//! of a sweep and the advice. And the rule for the temperature of a turbulent run, [`FieldGrowth`]; every other carried quantity has
//! [`crate::growth_guard`]. The rule knows numbers only; the caller names the quantity and ends the run.

use crate::case::Case;
use rcfd_mesh::Mesh;

/// Sweeps that set the measure; none of them gives a verdict.
pub(crate) const FIRST: usize = 10;
/// A change this many times the measure is growth.
pub(crate) const FACTOR: f64 = 100.0;

/// The place and the size of the largest change of a field that grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grown {
    pub cell: usize,
    pub change: f64,
}

/// The largest change of a sweep with its cell, and the extremes of the values before it.
pub(crate) fn largest_change(before: &[f64], after: &[f64]) -> (Grown, [f64; 2]) {
    let mut most = Grown { cell: 0, change: 0.0 };
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for (cell, (old, new)) in before.iter().zip(after).enumerate() {
        let change = (new - old).abs();
        if change > most.change {
            most = Grown { cell, change };
        }
        (lo, hi) = (lo.min(*old), hi.max(*old));
    }
    (most, [lo, hi])
}

/// What to do first about a quantity that grows while the flow carries it, for the message; empty where nothing is known. `steep` counts
/// the steep faces of a flow without `solver.velocity_correction = "face_flux"`, and is 0 with it.
pub(crate) fn advice(case: &Case, mesh: &Mesh, steep: usize) -> String {
    let mut text = String::new();
    if steep > 0 {
        text += "if the flow itself runs away on the steep faces, set solver.velocity_correction = \"face_flux\" first (ADR 0084); ";
    }
    if crate::upwind_gradient_opt::rule(case, mesh).is_some() {
        text += "on tetrahedra also set solver.linear_upwind_gradient = \"point_neighbours\" (ADR 1670); ";
    }
    text
}

/// Watches one field. A new or continued run starts with a new one.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldGrowth {
    sweeps: usize,
    /// Largest change of the first [`FIRST`] sweeps.
    first: f64,
    /// The changes of the last sweeps in a row that were large beside the measure without the present range.
    creep: Vec<f64>,
}

impl FieldGrowth {
    /// Slow growth, with the numbers of ADR 1853: so many sweeps in a row, a rise from the first to the last of them, a range of the
    /// field over the measure, and the part of the largest value that is rounding.
    const CREEP_SWEEPS: usize = 50;
    const CREEP_RISE: f64 = 1.1;
    const CREEP_RANGE: f64 = 1e4;
    const CREEP_FLOOR: f64 = 1e-6;

    /// Takes the values before and after a sweep. The field grows when its largest change is more than [`FACTOR`]
    /// times the larger of two measures: the largest change of the first sweeps, and a thousandth of the range of `before`. That range
    /// grows with the field and hides a growth of less than about 10 % to a sweep, so the field also grows when its change stays
    /// that large beside the first measure alone for [`FieldGrowth::CREEP_SWEEPS`] sweeps, rises, and has made a large range.
    pub(crate) fn check(&mut self, before: &[f64], after: &[f64]) -> Option<Grown> {
        let (most, [lo, hi]) = largest_change(before, after);
        self.sweeps += 1;
        if self.sweeps <= FIRST {
            self.first = self.first.max(most.change);
            return None;
        }
        let own = self.first.max(Self::CREEP_FLOOR * lo.abs().max(hi.abs()));
        if most.change > FACTOR * own {
            self.creep.push(most.change);
            if self.creep.len() > Self::CREEP_SWEEPS {
                self.creep.remove(0);
            }
        } else {
            self.creep.clear();
        }
        let fast = most.change > FACTOR * self.first.max(1e-3 * (hi - lo));
        let slow = self.creep.len() == Self::CREEP_SWEEPS
            && most.change >= Self::CREEP_RISE * self.creep[0]
            && hi - lo > Self::CREEP_RANGE * own;
        (fast || slow).then_some(most)
    }
}

#[cfg(test)]
mod tests {
    use super::{advice, FieldGrowth};
    use crate::case::Case;
    use rcfd_mesh::{gen, Mesh};

    /// D8, amendment 11: each line of the advice where it holds, and only there.
    #[test]
    fn l2_the_advice_names_what_the_run_lacks() {
        let case = |more: &str| {
            Case::parse_toml(&format!(
                "[boundaries.lid]\nvelocity = \"fixed\"\n[boundaries.walls]\nvelocity = \"fixed\"\n\
                 [solver]\nalgorithm = \"simplec\"\nconvection = \"linear_upwind\"\n{more}"
            ))
            .unwrap()
        };
        let bricks = gen::box_mesh([2, 2, 2], [1.0; 3], [gen::Grading::Uniform; 3]).unwrap();
        let corners = vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let faces = vec![vec![1, 2, 3], vec![0, 3, 2], vec![0, 1, 3], vec![0, 2, 1]];
        let side = rcfd_mesh::BoundarySpec {
            name: "side".into(),
            kind: rcfd_mesh::PatchKind::Wall,
            faces: faces.clone(),
        };
        let tetrahedron = Mesh::from_cell_faces(corners, &[faces], &[side]).unwrap();
        let (plain, points) = (case(""), case("linear_upwind_gradient = \"point_neighbours\"\n"));
        assert_eq!(advice(&plain, &bricks, 0), "");
        let flow = advice(&plain, &bricks, 3);
        assert!(
            flow.contains("face_flux") && !flow.contains("point_neighbours"),
            "{flow}"
        );
        let both = advice(&plain, &tetrahedron, 3);
        assert!(both.find("face_flux") < both.find("point_neighbours"), "{both}");
        assert!(both.contains("face_flux"), "{both}");
        assert_eq!(advice(&points, &tetrahedron, 0), "");
    }

    /// The sweep at which a field of range 1 is seen to grow, when a cell in its middle swings by `change(n)` in sweep `n`.
    fn seen(change: impl Fn(usize) -> f64) -> Option<usize> {
        let mut g = FieldGrowth::default();
        let mut now = [0.0, 0.5, 1.0];
        (1..=400).find(|&n| {
            let before = now;
            now[1] += if n % 2 == 0 { change(n) } else { -change(n) };
            g.check(&before, &now).is_some_and(|m| m.cell == 1)
        })
    }

    /// L2 and L3 of ADR 1852 on made-up series: a growth of 1.24 to a sweep from sweep 13 on, a run that settles, and one that
    /// starts settled and is disturbed by rounding.
    #[test]
    fn l2_l3_the_rule_sees_growth_and_nothing_else() {
        let grows = seen(|n| {
            if n < 13 {
                0.5_f64.powi(n as i32)
            } else {
                1e-4 * 1.24_f64.powi(n as i32 - 13)
            }
        });
        println!("L2 a growing series is seen at sweep {grows:?}");
        assert!(grows.is_some_and(|n| n < 100));
        assert_eq!(seen(|n| 0.9_f64.powi(n as i32)), None);
        // amendment 6: slow growth of a one-sided change, 1.9 % to a sweep; the same size without a rise is left alone
        let one_sided = |rate: f64| {
            let mut g = FieldGrowth::default();
            let mut now = [0.0, 100.0];
            (1..=2000).find(|&n| {
                let before = now;
                now[1] += if n <= 10 { 1e-3 } else { rate.powi(n) };
                g.check(&before, &now).is_some()
            })
        };
        let slow = one_sided(1.019);
        println!("L2 a growth of 1.9 % is seen at sweep {slow:?}");
        assert!(slow.is_some_and(|n| n < 300));
        assert_eq!(one_sided(1.0), None);
        assert_eq!(seen(|n| if n % 2 == 0 { 1e-15 } else { 3e-13 }), None);
    }
}
