//! N7 of ADR 1791 (F-1735): the thinning of a long series keeps its extremes where values are missing, and picks the same
//! points as before where none is.

use rcfd_workspace::decimate_minmax;

/// The rule before F-1735.
fn before(points: &[[f64; 2]], most: usize) -> Vec<[f64; 2]> {
    let (n, nb) = (points.len(), (most - 2) / 2);
    let mut keep = vec![0];
    for b in 0..nb {
        let (s, e) = (1 + b * (n - 2) / nb, 1 + (b + 1) * (n - 2) / nb);
        let (mut lo, mut hi) = (s, s);
        for i in s..e {
            if points[i][1] < points[lo][1] {
                lo = i;
            }
            if points[i][1] > points[hi][1] {
                hi = i;
            }
        }
        keep.push(lo.min(hi));
        if lo != hi {
            keep.push(lo.max(hi));
        }
    }
    keep.push(n - 1);
    keep.into_iter().map(|i| points[i]).collect()
}

#[test]
fn n7_missing_values_hide_no_extreme() {
    // 100 points, 10 buckets of 9 or 10; each begins with a missing value and has one peak and one dip
    let mut points: Vec<[f64; 2]> = (0..102).map(|i| [i as f64, 0.0]).collect();
    for b in 0..10 {
        points[1 + 10 * b][1] = f64::NAN;
        points[4 + 10 * b][1] = 1.0 + b as f64;
        points[7 + 10 * b][1] = -1.0 - b as f64;
    }
    let few = decimate_minmax(&points, 22);
    assert_eq!(few.len(), 22);
    for b in 0..10 {
        for i in [4 + 10 * b, 7 + 10 * b] {
            assert!(few.contains(&points[i]), "point {i} is gone: {few:?}");
        }
    }

    let mut seed = 7u64;
    for _ in 0..1000 {
        let all: Vec<[f64; 2]> = (0..300)
            .map(|i| {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                [i as f64, (seed >> 58) as f64]
            })
            .collect();
        assert_eq!(decimate_minmax(&all, 40), before(&all, 40));
    }
}
