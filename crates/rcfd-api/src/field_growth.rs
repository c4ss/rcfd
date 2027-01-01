//! The one rule for a carried quantity that grows from sweep to sweep without limit (F-1796, ADR 1852 D8). It knows numbers only:
//! the values before and after each sweep go in, a verdict comes out. The caller names the quantity and ends the run.

/// Watches one field. A new or continued run starts with a new one.
#[derive(Debug, Clone, Default)]
pub(crate) struct FieldGrowth {
    sweeps: usize,
    /// Largest change of the first [`FieldGrowth::FIRST`] sweeps.
    first: f64,
}

/// The place and the size of the largest change of a field that grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Grown {
    pub cell: usize,
    pub change: f64,
}

impl FieldGrowth {
    /// Sweeps that set the measure; none of them gives a verdict.
    pub(crate) const FIRST: usize = 10;
    /// A change this many times the measure is growth.
    pub(crate) const FACTOR: f64 = 100.0;

    /// Takes the values before and after a sweep. The field grows when its largest change is more than [`FieldGrowth::FACTOR`]
    /// times the larger of two measures: the largest change of the first sweeps, and a thousandth of the range of `before`.
    pub(crate) fn check(&mut self, before: &[f64], after: &[f64]) -> Option<Grown> {
        let (most, [lo, hi]) = largest_change(before, after);
        self.sweeps += 1;
        if self.sweeps <= Self::FIRST {
            self.first = self.first.max(most.change);
            return None;
        }
        (most.change > Self::FACTOR * self.first.max(1e-3 * (hi - lo))).then_some(most)
    }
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

#[cfg(test)]
mod tests {
    use super::FieldGrowth;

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
        assert_eq!(seen(|n| if n % 2 == 0 { 1e-15 } else { 3e-13 }), None);
    }
}
