//! A gap that depends on the place (F-1660, ADR 1742): a function of the undeformed position, taken at the points of the
//! contactor surface.

use super::*;
use std::sync::Arc;

/// A gap by the place, and the text that says what it is.
#[derive(Clone)]
pub struct PlaceGap {
    said: String,
    value: Arc<dyn Fn(Vec3) -> f64 + Send + Sync>,
}

impl PlaceGap {
    /// The gap `value(x)`, m, below 0 an interference. `said` stands for the function where two pairs are compared and in the
    /// `Debug` form, so it must hold all that the values depend on.
    pub fn new(said: impl Into<String>, value: impl Fn(Vec3) -> f64 + Send + Sync + 'static) -> PlaceGap {
        PlaceGap {
            said: said.into(),
            value: Arc::new(value),
        }
    }

    /// The value at `x`, refused if it is not finite.
    fn at(&self, pair: usize, x: Vec3) -> Result<f64> {
        let v = (self.value)(x);
        if v.is_finite() {
            return Ok(v);
        }
        Err(FemError::InvalidValue {
            key: "gap by the place",
            reason: format!(
                "pair {pair}: it has no finite value at the contact point ({:e}, {:e}, {:e})",
                x[0], x[1], x[2]
            ),
        })
    }

    /// The values at the entries of a pair: its nodes, its Gauss points, or for a mortar pair the averages over the points of
    /// each node. Points with one value give that value, not its rounded average.
    pub(super) fn at_entries(
        &self,
        pair: usize,
        reference: &[Vec3],
        nodes: &[usize],
        points: Option<&[GaussPoint]>,
        mortar: Option<&[Vec<(usize, f64)>]>,
    ) -> Result<Vec<f64>> {
        let Some(points) = points else {
            return nodes.iter().map(|&n| self.at(pair, reference[n])).collect();
        };
        let values: Vec<f64> = points
            .iter()
            .map(|p| self.at(pair, p.place(reference)))
            .collect::<Result<_>>()?;
        let Some(mortar) = mortar else {
            return Ok(values);
        };
        let average = |list: &Vec<(usize, f64)>| {
            let first = list.first().map_or(0.0, |&(g, _)| values[g]);
            if list.iter().all(|&(g, _)| values[g] == first) {
                first
            } else {
                list.iter().map(|&(g, c)| c * values[g]).sum()
            }
        };
        Ok(mortar.iter().map(average).collect())
    }
}

impl std::fmt::Debug for PlaceGap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("PlaceGap").field(&self.said).finish()
    }
}

impl PartialEq for PlaceGap {
    fn eq(&self, other: &PlaceGap) -> bool {
        self.said == other.said
    }
}

impl GaussPoint {
    fn place(&self, reference: &[Vec3]) -> Vec3 {
        let mut x = [0.0; 3];
        for (&v, w) in self.nodes.iter().zip(&self.weights) {
            for k in 0..3 {
                x[k] += w * reference[v][k];
            }
        }
        x
    }
}

impl ContactSet {
    /// The undeformed places at which the gap of pair `pair` is taken: its nodes or its Gauss points.
    pub fn places(&self, pair: usize) -> Vec<Vec3> {
        let p = &self.pairs[pair];
        match &p.points {
            Some(points) => points.iter().map(|g| g.place(&self.reference)).collect(),
            None => p.nodes.iter().map(|&n| self.reference[n]).collect(),
        }
    }
}
