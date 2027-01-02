//! The period of a series of values (F-1622, ADR 1703 D3), and whether the mean of a swinging series has come to rest
//! (F-1858, ADR 1914).

/// A lag counts as a repeat when [`repeat_error`] is at most this.
pub const REPEAT_LIMIT: f64 = 0.1;
/// Lags count only after [`repeat_error`] has been above this once: a smooth series differs little from itself at small lags.
const APART: f64 = 0.5;
/// The longest lag looked at.
const MAX_LAG: usize = 5000;

/// `sqrt(mean((y[i+lag] - y[i])^2) / (2 s^2))` with the variance `s^2` of all values: 0 for a series that repeats after `lag`
/// values, about 1 for values without relation (section D3 of ADR 1703).
pub fn repeat_error(y: &[f64], lag: usize) -> f64 {
    lag_error(y, lag, variance(y))
}

/// The plain mean.
pub fn mean(y: &[f64]) -> f64 {
    y.iter().sum::<f64>() / y.len() as f64
}

fn variance(y: &[f64]) -> f64 {
    let m = mean(y);
    y.iter().map(|v| (v - m) * (v - m)).sum::<f64>() / y.len() as f64
}

fn lag_error(y: &[f64], lag: usize, var: f64) -> f64 {
    let d: f64 = y[lag..].iter().zip(y).map(|(b, a)| (b - a) * (b - a)).sum();
    (d / (y.len() - lag) as f64 / (2.0 * var)).sqrt()
}

/// The period of a series in samples with its [`repeat_error`], or why there is none.
pub fn period(y: &[f64]) -> Result<(usize, f64), String> {
    if y.iter().any(|v| !v.is_finite()) {
        return Err("a value is not finite".into());
    }
    if y.len() < 4 {
        return Err("too few values".into());
    }
    let (lo, hi) = range(y);
    if hi - lo <= 1e-12 * lo.abs().max(hi.abs()) {
        return Err("the value is constant".into());
    }
    let var = variance(y);
    let half = (y.len() / 2).min(MAX_LAG);
    let mut apart = false;
    let mut best: Option<(usize, f64)> = None;
    for lag in 1..=half + 1 {
        let r = lag_error(y, lag, var);
        if !apart {
            apart = r > APART;
        } else if r <= REPEAT_LIMIT {
            if best.map_or(true, |b| r < b.1) {
                best = Some((lag, r));
            }
        } else if best.is_some() {
            break;
        }
    }
    best.filter(|b| b.0 <= half).ok_or_else(|| {
        format!(
            "the values do not repeat within {half} iterations ({})",
            if half < MAX_LAG {
                "half of the window"
            } else {
                "the longest period looked for"
            }
        )
    })
}

/// Smallest and largest value.
pub fn range(y: &[f64]) -> (f64, f64) {
    y.iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)))
}

/// Two windows of a drifting series count as no nearer to an end than this (ADR 1914 D3).
const MOST_RATIO: f64 = 0.9;

/// What [`settled_mean`] found.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettledMean {
    /// Mean over the last [`samples`](Self::samples) values.
    pub mean: f64,
    /// Length of a window.
    pub samples: usize,
    /// The period, when the series has one that fits into a window.
    pub period: Option<usize>,
    /// How far the mean still moves, divided by the mean when asked for.
    pub change: f64,
}

/// How far the mean of the last `len` values still moves, and that mean: from the means of the last three windows (ADR 1914 D3).
/// For a series that goes to its end by the same factor in each window this is the way left.
fn way_left(y: &[f64], len: usize) -> (f64, f64) {
    let n = y.len();
    let of = |k: usize| mean(&y[n - (k + 1) * len..n - k * len]);
    let (last, middle, first) = (of(0), of(1), of(2));
    let (old, new) = (middle - first, last - middle);
    let ratio = if old * new > 0.0 {
        (new / old).min(MOST_RATIO)
    } else {
        0.0
    };
    let factor = (ratio / (1.0 - ratio)).max(1.0);
    (old.abs().max(factor * new.abs()), last)
}

/// Whether the mean over about `window` values has come to rest within `tolerance`. The windows are whole cycles where the last
/// `2 window` values have a period; then three of them are needed. Without one the test must hold for `window` values in a row,
/// since two means can agree by chance in passing, which needs `4 window` values. `None` also with a value that is not finite.
pub fn settled_mean(y: &[f64], window: usize, tolerance: f64, relative: bool) -> Option<SettledMean> {
    if window == 0 || y.len() < 2 * window {
        return None;
    }
    let found = period(&y[y.len() - 2 * window..]).ok().map(|p| p.0);
    // a period is at most half of the values looked at, so it fits into the window
    let (samples, needed, ends) = match found {
        Some(p) => (window / p * p, 3 * (window / p * p), 1),
        None => (window, 4 * window, window),
    };
    let used = &y[y.len().checked_sub(needed)?..];
    if used.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let mut out: Option<SettledMean> = None;
    for back in 0..ends {
        let (mut change, mean) = way_left(&used[..used.len() - back], samples);
        if relative {
            change /= mean.abs().max(f64::MIN_POSITIVE);
        }
        if change.is_nan() || change > tolerance {
            return None;
        }
        out.get_or_insert(SettledMean {
            mean,
            samples,
            period: found,
            change,
        });
    }
    out
}
