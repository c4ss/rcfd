//! The outcomes of a motion's history (F-1072, ADR 1260; ADR 0941 D7): spin-up, balance speed, overspeed, runaway and
//! oscillation, each by a rule and with parameters fixed in ADR 1260 (the spin-up's final speed also ADR 1363). [`classify`] is a pure function of a
//! [`MotionHistory`], so the rules are tested on histories that no flow run made.

use crate::motion_history::MotionHistory;
use serde_json::{json, Value};

/// The relative band of a steady speed, of a balanced torque and of the least amplitude.
pub const DELTA: f64 = 0.01;
/// The end window as a share of the run's duration.
pub const WINDOW: f64 = 0.2;
/// The fractions of the final speed whose times a spin-up reports; the first also bounds its start speed.
pub const FRACTIONS: [f64; 4] = [0.5, 1.0 - 1.0 / std::f64::consts::E, 0.9, 0.95];
/// A predicted balance counts up to this many times the end speed.
pub const REACH: f64 = 10.0;
/// A speed is at a limit's bound within this share of the bound.
pub const AT_BOUND: f64 = 1e-9;
/// The overspeed events listed in the summary; more are counted.
pub const LISTED: usize = 20;
const MIN_ROWS: usize = 10;
const MIN_WINDOW: usize = 5;

/// What the final speed of a spin-up is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinalSpeed {
    /// The balance speed.
    Balance,
    /// The mean of an oscillation.
    OscillationMean,
    /// The speed at the end of the run, which is not steady there.
    EndOfRun,
}

/// A spin-up.
#[derive(Debug, Clone, PartialEq)]
pub struct SpinUp {
    /// The final speed [rad/s].
    pub final_speed: f64,
    /// What it is.
    pub of: FinalSpeed,
    /// (fraction of the final speed, time from the start [s]) of [`FRACTIONS`]; a fraction not reached is left out.
    pub times: Vec<(f64, f64)>,
}

/// The torque balance at the end of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct Balance {
    /// Whether the rule fires: the speed is steady over the end window and the torques balance.
    pub steady: bool,
    /// Steady: the mean speed over the end window; else the predicted balance speed, if there is one [rad/s].
    pub speed: Option<f64>,
    /// The range of the speed over the end window [rad/s].
    pub range: f64,
    /// The mean net torque over the end window [N m].
    pub net_torque: f64,
}

/// A stay at or beyond a bound of a limit connector on the speed.
#[derive(Debug, Clone, PartialEq)]
pub struct Overspeed {
    /// The limit connector.
    pub connector: String,
    /// The bound reached [rad/s].
    pub bound: f64,
    /// When the speed reached it [s].
    pub start: f64,
    /// The last row at or beyond it [s].
    pub end: f64,
    /// The extreme speed of the stay [rad/s].
    pub extreme: f64,
}

/// A speed that still rises at the end of the run with no balance ahead.
#[derive(Debug, Clone, PartialEq)]
pub struct Runaway {
    /// The speed at the end [rad/s].
    pub speed: f64,
    /// The net torque at the end [N m].
    pub net_torque: f64,
    /// The balance speed predicted outside the range, if any [rad/s].
    pub predicted: Option<f64>,
}

/// An oscillation of the speed about its mean over the last half of the run.
#[derive(Debug, Clone, PartialEq)]
pub struct Oscillation {
    /// The mean period [s].
    pub period: f64,
    /// Half the range of the speed [rad/s].
    pub amplitude: f64,
    /// The mean speed over whole periods [rad/s].
    pub mean: f64,
    /// The largest less the smallest period over the mean one.
    pub period_spread: f64,
}

/// The outcomes of a history. A rule that did not fire is `None`, empty or, for the balance, not steady.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Outcomes {
    /// Why the history was not classified, if it was not.
    pub not_classified: Option<String>,
    /// Spin-up.
    pub spin_up: Option<SpinUp>,
    /// Balance (`None` only when not classified).
    pub balance: Option<Balance>,
    /// Overspeed events, in the order of the limits and of time.
    pub overspeed: Vec<Overspeed>,
    /// Runaway.
    pub runaway: Option<Runaway>,
    /// Oscillation.
    pub oscillation: Option<Oscillation>,
}

impl Outcomes {
    /// The names of the rules that fired.
    pub fn fired(&self) -> Vec<&'static str> {
        [
            ("spin_up", self.spin_up.is_some()),
            ("balance", self.balance.as_ref().is_some_and(|b| b.steady)),
            ("overspeed", !self.overspeed.is_empty()),
            ("runaway", self.runaway.is_some()),
            ("oscillation", self.oscillation.is_some()),
        ]
        .iter()
        .filter(|r| r.1)
        .map(|r| r.0)
        .collect()
    }

    /// The outcomes as they stand in the summary.
    pub fn to_json(&self) -> Value {
        if let Some(why) = &self.not_classified {
            return json!({ "not_classified": why });
        }
        json!({
            "spin_up": self.spin_up.as_ref().map(|s| json!({
                "final_speed": s.final_speed,
                "final_speed_is": match s.of {
                    FinalSpeed::Balance => "balance",
                    FinalSpeed::OscillationMean => "oscillation_mean",
                    FinalSpeed::EndOfRun => "end_of_run",
                },
                "times": s.times.iter().map(|(f, t)| json!({"fraction": f, "time": t})).collect::<Vec<_>>(),
            })),
            "balance": self.balance.as_ref().map(|b| json!({
                "steady": b.steady, "speed": b.speed, "range": b.range, "net_torque": b.net_torque,
            })),
            "overspeed": {
                "count": self.overspeed.len(),
                "events": self.overspeed.iter().take(LISTED).map(|e| json!({
                    "connector": e.connector, "bound": e.bound, "start": e.start, "end": e.end, "extreme": e.extreme,
                })).collect::<Vec<_>>(),
            },
            "runaway": self.runaway.as_ref().map(|r| json!({
                "speed": r.speed, "net_torque": r.net_torque, "predicted_balance": r.predicted,
            })),
            "oscillation": self.oscillation.as_ref().map(|o| json!({
                "period": o.period, "amplitude": o.amplitude, "mean": o.mean, "period_spread": o.period_spread,
            })),
        })
    }
}

/// The time mean of `y` (trapezoidal).
fn mean(t: &[f64], y: &[f64]) -> f64 {
    let sum: f64 = (1..t.len()).map(|i| 0.5 * (y[i] + y[i - 1]) * (t[i] - t[i - 1])).sum();
    sum / (t[t.len() - 1] - t[0])
}

/// The least and the largest value.
fn bounds(y: &[f64]) -> (f64, f64) {
    y.iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)))
}

/// Where the line from row `i - 1` to row `i` crosses `level`.
fn crossing(t: &[f64], y: &[f64], i: usize, level: f64) -> f64 {
    let d = y[i] - y[i - 1];
    if d == 0.0 {
        return t[i];
    }
    t[i - 1] + ((level - y[i - 1]) / d).clamp(0.0, 1.0) * (t[i] - t[i - 1])
}

/// The rules of ADR 1260 on `h`.
pub fn classify(h: &MotionHistory) -> Outcomes {
    let refuse = |why: String| Outcomes {
        not_classified: Some(why),
        ..Outcomes::default()
    };
    if !h.solved {
        return refuse("the speed of a prescribed motion is an input".into());
    }
    let (t, w, net) = (&h.time[..], &h.speed[..], h.net_torque());
    let n = t.len();
    if n < MIN_ROWS {
        return refuse(format!("{n} rows; at least {MIN_ROWS} are needed"));
    }
    if !(t.iter().chain(w).chain(&net).all(|x| x.is_finite()) && t[n - 1] > t[0]) {
        return refuse("a time, speed or torque is not finite".into());
    }
    let from = |share: f64| t.partition_point(|&x| x < t[n - 1] - share * (t[n - 1] - t[0]));
    let e = from(WINDOW);
    if n - e < MIN_WINDOW {
        return refuse(format!(
            "{} rows in the last fifth of the run; at least {MIN_WINDOW} are needed",
            n - e
        ));
    }
    let predicted = predicted_balance(&w[e..], &net[e..]);
    let balance = balance(h, e, &net, predicted);
    let oscillation = oscillation(&t[from(0.5)..], &w[from(0.5)..], w);
    let runaway = runaway(h, e, &net, predicted);
    let spin_up = if runaway.is_some() {
        None
    } else if let (true, Some(speed)) = (balance.steady, balance.speed) {
        spin_up(t, w, speed, FinalSpeed::Balance)
    } else if let Some(o) = &oscillation {
        spin_up(t, w, o.mean, FinalSpeed::OscillationMean)
    } else {
        spin_up(t, w, w[n - 1], FinalSpeed::EndOfRun)
    };
    Outcomes {
        not_classified: None,
        spin_up,
        balance: Some(balance),
        overspeed: overspeed(h),
        runaway,
        oscillation,
    }
}

/// The zero of the least-squares line of the net torque against the speed, where the torque falls with the speed.
fn predicted_balance(w: &[f64], net: &[f64]) -> Option<f64> {
    let k = w.len() as f64;
    let (mw, mn) = (w.iter().sum::<f64>() / k, net.iter().sum::<f64>() / k);
    let sww: f64 = w.iter().map(|x| (x - mw).powi(2)).sum();
    let swn: f64 = w.iter().zip(net).map(|(x, y)| (x - mw) * (y - mn)).sum();
    let slope = swn / sww;
    (slope < 0.0).then(|| mw - mn / slope).filter(|x| x.is_finite())
}

/// The balance over the rows from `e`.
fn balance(h: &MotionHistory, e: usize, net: &[f64], predicted: Option<f64>) -> Balance {
    let (t, w) = (&h.time[e..], &h.speed[e..]);
    let (lo, hi) = bounds(w);
    let m = mean(t, w);
    let mn = mean(t, &net[e..]);
    let gross = std::iter::once(&h.fluid_torque)
        .chain(h.connectors.iter().map(|c| &c.torque))
        .map(|x| mean(t, &x[e..]).abs())
        .sum::<f64>()
        / 2.0;
    let steady = m != 0.0 && hi - lo <= DELTA * m.abs() && mn.abs() <= DELTA * gross;
    Balance {
        steady,
        speed: if steady { Some(m) } else { predicted },
        range: hi - lo,
        net_torque: mn,
    }
}

/// A runaway, read over the rows from `e` in the direction of the end speed.
fn runaway(h: &MotionHistory, e: usize, net: &[f64], predicted: Option<f64>) -> Option<Runaway> {
    let end = *h.speed.last()?;
    let s = end.signum();
    let w: Vec<f64> = h.speed.iter().map(|x| s * x).collect();
    let we = s * end;
    let last = *net.last()?;
    let (_, top) = bounds(&w);
    let mut high = f64::NEG_INFINITY;
    let falls = w[e..].iter().any(|&x| {
        high = high.max(x);
        high - x > DELTA * we
    });
    let rises = we >= top && we - w[e] > DELTA * we && !falls;
    let driven = s * last > 0.0 && s * mean(&h.time[e..], &net[e..]) > 0.0;
    let in_range = |x: f64| s * x <= REACH * we && h.table_range.is_none_or(|(lo, hi)| (lo..=hi).contains(&x));
    (rises && driven && !predicted.is_some_and(in_range)).then_some(Runaway {
        speed: end,
        net_torque: last,
        predicted,
    })
}

/// An oscillation over the rows `t`, `w` (the last half) of the history of speeds `all`.
fn oscillation(t: &[f64], w: &[f64], all: &[f64]) -> Option<Oscillation> {
    let (lo, hi) = bounds(all);
    let peak = lo.abs().max(hi.abs());
    if t.len() < 2 || peak == 0.0 {
        return None;
    }
    let (m, band) = (mean(t, w), 0.5 * DELTA * peak);
    // the upward crossings of the mean: (row after it, time), each between a stay below and one above the band
    let mut ups: Vec<(usize, f64)> = Vec::new();
    let (mut below, mut last) = (false, None);
    for i in 0..w.len() {
        if i > 0 && w[i - 1] < m && w[i] >= m {
            last = Some((i, crossing(t, w, i, m)));
        }
        if w[i] < m - band {
            below = true;
        } else if w[i] > m + band && below {
            below = false;
            ups.extend(last);
        }
    }
    let (&(i0, t0), &(i1, t1)) = (ups.first()?, ups.last()?);
    if ups.len() < 3 {
        return None;
    }
    let whole = &w[i0..i1];
    let (a, b) = bounds(whole);
    let amplitude = 0.5 * (b - a);
    let period = (t1 - t0) / (ups.len() - 1) as f64;
    let (short, long) = bounds(&ups.windows(2).map(|p| p[1].1 - p[0].1).collect::<Vec<f64>>());
    (amplitude >= DELTA * peak).then(|| Oscillation {
        period,
        amplitude,
        mean: mean(&t[i0..=i1], &w[i0..=i1]),
        period_spread: (long - short) / period,
    })
}

/// The least size of a spin-up's final speed as a share of the largest size of the speed (F-1298, ADR 1363): what is left of
/// a motion that comes to rest is no final speed.
fn least_share(of: FinalSpeed) -> f64 {
    match of {
        FinalSpeed::EndOfRun => FRACTIONS[0],
        FinalSpeed::Balance | FinalSpeed::OscillationMean => DELTA,
    }
}

/// A spin-up to the final speed `f`.
fn spin_up(t: &[f64], w: &[f64], f: f64, of: FinalSpeed) -> Option<SpinUp> {
    let (s, size) = (f.signum(), f.abs());
    let w: Vec<f64> = w.iter().map(|x| s * x).collect();
    let half = FRACTIONS[0] * size;
    if size == 0.0 || w[0] > half {
        return None;
    }
    let (lo, hi) = bounds(&w);
    if size < least_share(of) * lo.abs().max(hi.abs()) {
        return None;
    }
    let first = w.iter().position(|&x| x >= half)?;
    if w[first..].iter().any(|&x| x < half) {
        return None;
    }
    let times = FRACTIONS
        .iter()
        .filter_map(|&k| {
            let i = w.iter().position(|&x| x >= k * size)?;
            let at = if i == 0 { t[0] } else { crossing(t, &w, i, k * size) };
            Some((k, at - t[0]))
        })
        .collect();
    Some(SpinUp {
        final_speed: f,
        of,
        times,
    })
}

/// The stays at or beyond the bounds of the limits on the speed.
fn overspeed(h: &MotionHistory) -> Vec<Overspeed> {
    let mut out = Vec::new();
    for l in &h.limits {
        for (bound, s) in [(l.max, 1.0), (l.min, -1.0)] {
            let Some(bound) = bound else { continue };
            // s turns a lower bound into an upper one
            let at = |x: f64| s * x >= s * bound - AT_BOUND * bound.abs();
            let mut i = 0;
            while i < l.speed.len() {
                if !at(l.speed[i]) {
                    i += 1;
                    continue;
                }
                let start = if i == 0 {
                    h.time[0]
                } else {
                    crossing(&h.time, &l.speed, i, bound)
                };
                let mut extreme = l.speed[i];
                while i < l.speed.len() && at(l.speed[i]) {
                    if s * l.speed[i] > s * extreme {
                        extreme = l.speed[i];
                    }
                    i += 1;
                }
                out.push(Overspeed {
                    connector: l.connector.clone(),
                    bound,
                    start,
                    end: h.time[i - 1],
                    extreme,
                });
            }
        }
    }
    out
}
