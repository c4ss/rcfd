//! Which wall a cell takes when two walls are equally near (F-1754, ADR 1810). The models choose the nearer wall face of a wall cell
//! with a plain comparison, so that in the corner of square cells the last digit of the distance decides. Here two walls count as
//! equally near when their distances agree to [`SAME_DISTANCE`], and the cell takes the one along which it moves faster.

use rcfd_fv::FvGeometry;

/// Two distances that differ by less than this part of the smaller one are the same distance.
pub const SAME_DISTANCE: f64 = 1e-6;

/// The cells with two or more equally near wall faces, and those faces.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EqualWalls(Vec<(usize, Vec<usize>)>);

impl EqualWalls {
    /// Of the wall faces `faces`, those that share their cell with another at the same smallest distance.
    pub fn of_wall_cells(g: &FvGeometry, faces: &[usize]) -> EqualWalls {
        let own = g.mesh.owner();
        let mut all: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
        for &f in faces {
            all.entry(own[f]).or_default().push(f);
        }
        let near = all.into_iter().map(|(c, mut at)| {
            keep_nearest(&mut at, |f| g.dn[f - g.n_internal]);
            (c, at)
        });
        EqualWalls(near.filter(|(_, at)| at.len() > 1).collect())
    }

    /// Put the face with the greatest `speed` of each such cell into `chosen`; whether any choice changed.
    pub fn choose(&self, chosen: &mut [usize], speed: impl Fn(usize) -> f64) -> bool {
        let mut changed = false;
        for (c, at) in &self.0 {
            let mut best = (at[0], speed(at[0]));
            for &f in &at[1..] {
                let s = speed(f);
                if s > best.1 {
                    best = (f, s);
                }
            }
            changed |= chosen[*c] != best.0;
            chosen[*c] = best.0;
        }
        changed
    }

    /// Cells with equally near walls.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// No cell has equally near walls.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Keep those of `at` whose distance agrees with the smallest one.
pub(crate) fn keep_nearest(at: &mut Vec<usize>, distance: impl Fn(usize) -> f64) {
    let least = at.iter().map(|&i| distance(i)).fold(f64::INFINITY, f64::min);
    at.retain(|&i| distance(i) <= least * (1.0 + SAME_DISTANCE));
}

/// The option `corner_wall` of the models: `first` (default) or `faster`.
pub(crate) fn faster(value: &str) -> std::result::Result<bool, String> {
    match value {
        "first" => Ok(false),
        "faster" => Ok(true),
        other => Err(format!("corner_wall = '{other}': use first or faster")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_faster_of_two_equally_near_walls_is_taken_whatever_their_order() {
        for order in [[7, 9], [9, 7]] {
            let walls = EqualWalls(vec![(1, order.to_vec())]);
            let mut chosen = vec![3, 7, usize::MAX];
            assert!(walls.choose(&mut chosen, |f| if f == 9 { 2.0 } else { 1.0 }));
            assert_eq!(chosen, [3, 9, usize::MAX]);
            assert!(!walls.choose(&mut chosen, |f| if f == 9 { 2.0 } else { 1.0 }));
        }
    }

    #[test]
    fn distances_equal_up_to_rounding_are_equal_and_others_are_not() {
        let d = [1.0, 1.0 + 1e-9, 1.0 + 1e-4, 1.0 - 1e-9];
        let mut at = vec![0, 1, 2, 3];
        keep_nearest(&mut at, |i| d[i]);
        assert_eq!(at, [0, 1, 3]);
        // the same lengths in millimetres
        let mut at = vec![0, 1, 2, 3];
        keep_nearest(&mut at, |i| 1e3 * d[i]);
        assert_eq!(at, [0, 1, 3]);
    }
}
