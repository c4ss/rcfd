//! What the watches over carried quantities share (F-1796, ADR 1852 D8; F-1797, ADR 1853): the numbers of the rule, and the largest
//! change of a sweep.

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
