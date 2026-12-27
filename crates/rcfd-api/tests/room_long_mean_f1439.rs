// ADR 1579: the record of this file, the primary ADR of its tests.
//! F-1439 (ADR 1579): the mean over a long time of the pressure behind the free-standing fan of ADR 1548, with its error. No
//! validation: no measured data of this fan exist. In the suite: the rule of the mean (K1), the comparison with a steady room (K2),
//! a run in pieces (K3). The ignored test `run_long_mean` makes the room in time in pieces of 1 s with the harness of ADR 1548:
//!
//! `F1439_FAN` (the test binary of `fan_free_standing_f1427.rs`), `F1439_START` (folder with `exit-quiet-3.json`, `fixed-quiet.json`
//! and `t05-more.state` of ADR 1548, and, if there, the steady room `steady-key.json`), `F1439_OUT` (folder; a run goes on from what
//! it finds there), `F1439_MINUTES`, `F1439_MOST` (steps of a piece, for a smoke run of two pieces).

use rcfd_mesh::fan_design::ComputerFan;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// Step of the run and length of a piece [s].
const DT: f64 = 5e-4;
/// What is thrown away, and the length of a block [s].
const FIRST: f64 = 4.0;
const BLOCK: f64 = 3.0;
/// The numbers of blocks after which the run is looked at, and the fewest that count.
const LOOKS: [usize; 3] = [8, 10, 12];
/// Largest standard error [Pa], and the band [Pa] of the comparison with a steady room.
const LIMIT: f64 = 0.33;
const BAND: f64 = 2.0;

// ---------------------------------------------------------------- the rule

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

/// Two-sided 95 % value of the t distribution for `n - 1` degrees of freedom.
fn student(n: usize) -> f64 {
    let t = [
        12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228, 2.201,
    ];
    t.get(n - 2).copied().unwrap_or(2.2)
}

/// Correlation time [s]: the integral of the autocorrelation up to its first zero, from means over 10 ms.
fn correlation_time(x: &[f64], dt: f64) -> f64 {
    let k = (0.01 / dt).round().max(1.0) as usize;
    let y: Vec<f64> = x.chunks_exact(k).map(mean).collect();
    let (n, m) = (y.len(), mean(&y));
    let of = |lag: usize| (0..n - lag).map(|i| (y[i] - m) * (y[i + lag] - m)).sum::<f64>() / (n - lag) as f64;
    let whole = of(0);
    let mut sum = 0.5;
    for lag in 1..n / 2 {
        let c = of(lag) / whole;
        if c <= 0.0 {
            break;
        }
        sum += c;
    }
    sum * k as f64 * dt
}

/// What a series says: the blocks that the error comes from, the mean of all whole blocks, its standard error, the half width of
/// the 95 % interval, the correlation time [s], and whether blocks were joined in pairs.
#[derive(Debug, Clone, Copy)]
struct Mean {
    n: usize,
    mean: f64,
    error: f64,
    half: f64,
    tau: f64,
    joined: bool,
}

impl Mean {
    fn enough(&self) -> bool {
        self.n >= LOOKS[0] && self.error <= LIMIT
    }
}

/// Standard error of the mean of blocks that may still know of their neighbours.
fn error_of(b: &[f64]) -> f64 {
    let (n, m) = (b.len() as f64, mean(b));
    let square = b.iter().map(|x| (x - m).powi(2)).sum::<f64>();
    let rho = b.windows(2).map(|w| (w[0] - m) * (w[1] - m)).sum::<f64>() / square;
    (square / (n - 1.0) / n * (1.0 + 2.0 * rho.max(0.0))).sqrt()
}

/// Whole blocks in a run of `steps` steps.
fn blocks(steps: usize, dt: f64) -> usize {
    ((steps as f64 * dt - FIRST) / BLOCK + 1e-9).max(0.0) as usize
}

/// The mean of a series from the start of the run, from at least two blocks.
fn judge(x: &[f64], dt: f64) -> Option<Mean> {
    let (first, len) = ((FIRST / dt).round() as usize, (BLOCK / dt).round() as usize);
    let n = blocks(x.len(), dt);
    if n < 2 {
        return None;
    }
    let kept = &x[first..first + n * len];
    let mut b: Vec<f64> = kept.chunks_exact(len).map(mean).collect();
    let tau = correlation_time(kept, dt);
    let joined = 2.0 * tau > BLOCK && n >= 4;
    if joined {
        b = b.chunks_exact(2).map(mean).collect();
    }
    let error = error_of(&b);
    Some(Mean {
        n: b.len(),
        mean: mean(kept),
        error,
        half: error * student(b.len()),
        tau,
        joined,
    })
}

/// The look at a run of this length, if it is one of the lengths fixed before.
fn look(x: &[f64], dt: f64) -> Option<Mean> {
    let whole = LOOKS
        .iter()
        .any(|n| x.len() == ((FIRST + *n as f64 * BLOCK) / dt).round() as usize);
    whole.then(|| judge(x, dt)).flatten()
}

/// Whether a steady room can stand for the mean in time, from their distance and the half width of the interval [Pa].
fn compare(distance: f64, half: f64) -> &'static str {
    if half > BAND {
        "cannot be said"
    } else if distance + half <= BAND {
        "agree"
    } else if distance - half > BAND {
        "do not agree"
    } else {
        "cannot be said"
    }
}

// ---------------------------------------------------------------- the plane of the jet, as in ADR 1548

/// Part of the ring `to` that lies in the ring `from`.
fn share(from: [f64; 2], to: [f64; 2]) -> f64 {
    let (a, b) = (from[0].max(to[0]), from[1].min(to[1]));
    if b <= a {
        0.0
    } else {
        (b * b - a * a) / (to[1] * to[1] - to[0] * to[0])
    }
}

/// The mean over the jet's part of the rings `edge` of `f(ring)`.
fn over_jet(edge: &[[f64; 2]], f: impl Fn(usize) -> f64) -> f64 {
    let fan = ComputerFan::rom_reference();
    let jet = [fan.r_hub, fan.r_tip + fan.tip_gap];
    let (mut sum, mut area) = (0.0, 0.0);
    for (i, e) in edge.iter().enumerate() {
        let a = share(jet, *e) * (e[1] * e[1] - e[0] * e[0]);
        if a > 0.0 {
            sum += a * f(i);
            area += a;
        }
    }
    sum / area
}

fn list(v: &Value) -> Vec<f64> {
    serde_json::from_value(v.clone()).unwrap()
}

fn edges(plane: &Value) -> Vec<[f64; 2]> {
    serde_json::from_value(plane["edge"].clone()).unwrap()
}

/// Linear between the points, the end values outside.
fn at(x: &[f64], y: &[f64], v: f64) -> f64 {
    let i = x.partition_point(|a| *a < v);
    if i == 0 || i == x.len() {
        return y[i.min(x.len() - 1)];
    }
    let s = (v - x[i - 1]) / (x[i] - x[i - 1]);
    y[i - 1] + s * (y[i] - y[i - 1])
}

/// The answer of the room for a passage: the mean of the pieces' planes, its pressure moved evenly so that its mean over the jet is
/// `to` (a piece keeps every tenth step of its plane).
fn answer(pieces: &[Value], to: f64) -> Value {
    let mut plane = pieces[0]["plane"].clone();
    let all: Vec<Vec<f64>> = pieces.iter().map(|p| list(&p["plane"]["p"])).collect();
    let p: Vec<f64> = (0..all[0].len())
        .map(|i| all.iter().map(|q| q[i]).sum::<f64>() / all.len() as f64)
        .collect();
    let shift = to - over_jet(&edges(&plane), |i| p[i]);
    println!("ANSWER the planes are moved by {shift:.4} Pa");
    plane["p"] = json!(p.iter().map(|p| p + shift).collect::<Vec<_>>());
    plane
}

// ---------------------------------------------------------------- the run

fn read(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

/// The columns `jet`, `edge` and `forward` of a piece.
fn series_of(csv: &str) -> [Vec<f64>; 3] {
    let mut out: [Vec<f64>; 3] = Default::default();
    for l in csv.lines().skip(1) {
        for (o, v) in out.iter_mut().zip(l.split(',').skip(1)) {
            o.push(v.parse().unwrap());
        }
    }
    out
}

/// The pieces `piece-001`, ... of a folder: their records and their series, one after the other.
fn pieces(out: &Path) -> (Vec<Value>, [Vec<f64>; 3]) {
    let (mut all, mut series): (Vec<Value>, [Vec<f64>; 3]) = Default::default();
    loop {
        let name = format!("piece-{:03}", all.len() + 1);
        let Ok(csv) = std::fs::read_to_string(out.join(format!("{name}.csv"))) else {
            return (all, series);
        };
        all.push(read(&out.join(format!("{name}.json"))));
        series.iter_mut().zip(series_of(&csv)).for_each(|(s, p)| s.extend(p));
    }
}

#[test]
#[ignore = "the room in time of ADR 1579, chosen by the environment"]
fn run_long_mean() {
    let env = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let [fan, start, out] = ["F1439_FAN", "F1439_START", "F1439_OUT"].map(|k| PathBuf::from(env(k).expect(k)));
    let minutes: f64 = env("F1439_MINUTES").map_or(1e6, |v| v.parse().unwrap());
    let smoke: Option<usize> = env("F1439_MOST").map(|v| v.parse().unwrap());
    let steps = smoke.unwrap_or((1.0 / DT).round() as usize);
    let (work, t0) = (out.join("work"), Instant::now());
    std::fs::create_dir_all(&work).unwrap();
    // the harness reads the profile of the passage from here
    let given = read(&start.join("exit-quiet-3.json"));
    std::fs::write(work.join("last.json"), json!({"profile": given["plane"]}).to_string()).unwrap();
    let state = out.join("now.state");
    if !state.exists() {
        std::fs::copy(start.join("t05-more.state"), &state).unwrap();
    }
    // it reads the run before by this name, and makes the next one as `t05-more`
    std::fs::write(work.join("t05-on.csv"), "").unwrap();
    std::fs::write(work.join("t05-on.json"), "{}").unwrap();
    let mut longest = Duration::ZERO;
    let how = loop {
        let (all, series) = pieces(&out);
        if let Some(m) = look(&series[0], DT) {
            println!("LOOK at {:.1} s: {m:?}", series[0].len() as f64 * DT);
            if m.enough() {
                break "enough";
            }
        }
        let last = (FIRST + LOOKS[2] as f64 * BLOCK) / DT;
        if series[0].len() as f64 >= last || (smoke.is_some() && all.len() >= 2) {
            break "the last look was made";
        }
        if t0.elapsed() + longest > Duration::from_secs_f64(60.0 * minutes) {
            break "the time is used up";
        }
        let before = Instant::now();
        std::fs::copy(&state, work.join("t05-on.state")).unwrap();
        let done = Command::new(&fan)
            .args(["--ignored", "--exact", "run_fan_free_standing", "--nocapture"])
            .envs([("F1427_TRACK", "more"), ("F1427_MOST", steps.to_string().as_str())])
            .env("F1427_START", &work)
            .env("F1427_OUT", &work)
            .env_remove("F1427_MINUTES")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&done.stdout);
        let name = format!("piece-{:03}", all.len() + 1);
        for l in text
            .lines()
            .filter(|l| l.starts_with("VERDICT") || l.starts_with("EXCHANGE"))
        {
            println!("{name} {l}");
        }
        let made = work.join("t05-more.json");
        assert!(
            done.status.success() && made.exists(),
            "{name} failed: {text}\n{}",
            String::from_utf8_lossy(&done.stderr)
        );
        // the state last: a run that is cut between two moves makes the piece again
        std::fs::rename(&made, out.join(format!("{name}.json"))).unwrap();
        std::fs::rename(work.join("t05-more.state"), &state).unwrap();
        std::fs::rename(work.join("t05-more.csv"), out.join(format!("{name}.csv"))).unwrap();
        longest = longest.max(before.elapsed());
    };
    let (all, series) = pieces(&out);
    let n = blocks(series[0].len(), DT);
    println!("RUN ends after {:.1} s, {n} blocks: {how}", series[0].len() as f64 * DT);
    let Some(m) = judge(&series[0], DT) else {
        return println!("MEAN none: fewer than two blocks");
    };
    let from = (FIRST / DT).round() as usize;
    let to = from + (n as f64 * BLOCK / DT).round() as usize;
    let kept = &all[from / steps..to / steps];
    let plane = answer(kept, m.mean);
    let held = read(&start.join("fixed-quiet.json"));
    let (r, p) = (list(&held["r"]), list(&held["held"]));
    let (edge, at_r, now) = (edges(&plane), list(&plane["r"]), list(&plane["p"]));
    let less = |i: usize| now[i] - at(&r, &p, at_r[i]);
    println!(
        "MEAN {m:?}, {}; against the pressure that exit/quiet held {:+.4} Pa, mean distance {:.4} Pa",
        if m.enough() {
            "enough"
        } else {
            "the fixed hours were not enough"
        },
        over_jet(&edge, less),
        over_jet(&edge, |i| less(i).abs())
    );
    let of = |k: usize| mean(&series[k][from..to]);
    let balance = all.iter().map(|a| a["balance"].as_f64().unwrap()).fold(0.0, f64::max);
    // by this name `fixed` of the harness brings the passage to rest against it
    let done = json!({
        "tag": "mean", "verdict": how, "n": to - from, "dt": DT, "forward": of(2), "mean": [of(0), of(1), of(2)], "range": [0.0, 0.0, 0.0],
        "balance": balance, "plane": plane, "blocks": m.n, "error": m.error, "half": m.half, "tau": m.tau, "joined": m.joined
    });
    std::fs::write(out.join("rest-body.json"), done.to_string()).unwrap();
    println!("BALANCE at most {balance:.2e}");
    let steady = start.join("steady-key.json");
    if steady.exists() {
        let steady = read(&steady)["mean"][0].as_f64().unwrap();
        let far = (steady - m.mean).abs();
        println!(
            "STEADY {steady:.4} Pa, {far:.4} Pa from the mean in time: {} (band {BAND} Pa); smallest band {:.4} Pa",
            compare(far, m.half),
            far + m.half
        );
    }
}

// ---------------------------------------------------------------- the tests

/// A step for the made-up series [s].
const COARSE: f64 = 0.01;

/// Evenly distributed numbers, then normal ones by the sum of twelve.
struct Dice(u64);

impl Dice {
    fn normal(&mut self) -> f64 {
        (0..12)
            .map(|_| {
                self.0 ^= self.0 << 13;
                self.0 ^= self.0 >> 7;
                self.0 ^= self.0 << 17;
                (self.0 >> 11) as f64 / (1u64 << 53) as f64
            })
            .sum::<f64>()
            - 6.0
    }

    /// `seconds` of a noise of unit deviation whose correlation falls as `exp(-t / tau)`.
    fn noise(&mut self, seconds: f64, tau: f64) -> Vec<f64> {
        let a = (-COARSE / tau).exp();
        let mut x = self.normal();
        (0..(seconds / COARSE).round() as usize)
            .map(|_| {
                x = a * x + (1.0 - a * a).sqrt() * self.normal();
                x
            })
            .collect()
    }
}

#[test]
fn k1_the_error_of_a_known_noise() {
    let mut dice = Dice(0x9E37_79B9_7F4A_7C15);
    let (tau, n) = (0.8f64, 10.0);
    // the mean over T of such a noise has the variance 2 tau/T (1 - tau/T)
    let kept = n * BLOCK;
    let want = (2.0 * tau / kept * (1.0 - tau / kept)).sqrt();
    let all: Vec<Mean> = (0..200)
        .map(|_| judge(&dice.noise(FIRST + kept, tau), COARSE).unwrap())
        .collect();
    let error = mean(&all.iter().map(|m| m.error).collect::<Vec<_>>());
    let inside = all.iter().filter(|m| m.mean.abs() <= m.half).count();
    println!("K1 error {error:.4}, known {want:.4}, {inside} of 200 intervals hold the mean");
    assert!((error / want - 1.0).abs() <= 0.25);
    assert!(inside >= 180);
    // blocks that know of each other: 1, 1, -1, -1, ... has a neighbour correlation of 1/2 - 1/8
    let b = [1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, -1.0];
    let plain = (8.0f64 / 7.0 / 8.0).sqrt();
    assert!((error_of(&b) / plain - (1.0f64 + 2.0 / 8.0).sqrt()).abs() < 1e-12);
}

#[test]
fn k1_when_a_run_is_looked_at() {
    let second = (1.0 / COARSE) as usize;
    let still = vec![1.0; 60 * second];
    let looked: Vec<usize> = (1..=60)
        .filter(|s| {
            let mut x = still[..s * second].to_vec();
            // not exactly still, so that the correlation is defined
            x.iter_mut()
                .enumerate()
                .for_each(|(i, x)| *x += 1e-3 * (i as f64).sin());
            look(&x, COARSE).is_some()
        })
        .collect();
    // two blocks that agree by chance end nothing; the looks are at 8, 10 and 12 blocks
    assert_eq!(looked, [28, 34, 40]);
    let few = Mean {
        n: 2,
        mean: 0.0,
        error: 0.0,
        half: 0.0,
        tau: 0.1,
        joined: false,
    };
    assert!(!few.enough() && Mean { n: 8, ..few }.enough());
}

#[test]
fn k1_a_slow_wave_and_a_start_that_dies() {
    let time = |s: f64| (0..(s / COARSE) as usize).map(|i| i as f64 * COARSE);
    let slow: Vec<f64> = time(28.0).map(|t| (t * std::f64::consts::TAU / 16.0).sin()).collect();
    let m = judge(&slow, COARSE).unwrap();
    println!("K1 slow wave {m:?}");
    assert!(m.joined && m.n == 4 && !m.enough());
    let mut dice = Dice(7);
    let noise = dice.noise(28.0, 0.3);
    let off: Vec<f64> = noise
        .iter()
        .zip(time(28.0))
        .map(|(x, t)| x + 3.0 * (1.0 - t / 3.0).max(0.0))
        .collect();
    let [a, b] = [&noise, &off].map(|x| judge(x, COARSE).unwrap().mean);
    assert!((a - b).abs() < 0.05);
}

#[test]
fn k2_whether_a_steady_room_can_stand_for_the_mean() {
    for (distance, half, want) in [
        (0.5, 1.2, "agree"),
        (0.5, 1.6, "cannot be said"),
        (1.5, 1.2, "cannot be said"),
        (2.5, 1.2, "cannot be said"),
        (3.5, 1.2, "do not agree"),
        (0.0, 2.1, "cannot be said"),
        (9.0, 2.1, "cannot be said"),
    ] {
        assert_eq!(compare(distance, half), want, "{distance} {half}");
    }
}

#[test]
fn k3_a_run_in_pieces() {
    let out = std::env::temp_dir().join(format!("rcfd-f1439-{}", std::process::id()));
    std::fs::create_dir_all(&out).unwrap();
    let whole: Vec<f64> = (0..30).map(|i| (i as f64).sin()).collect();
    let edge = [[0.0, 0.02], [0.02, 0.04], [0.04, 0.05], [0.05, 0.07]];
    for (k, part) in whole.chunks(10).enumerate() {
        let mut csv = String::from("time,jet,edge,forward\n");
        for (i, x) in part.iter().enumerate() {
            csv += &format!("{},{x:e},{:e},{:e}\n", i + 1, 2.0 * x, 3.0 * x);
        }
        let name = format!("piece-{:03}", k + 1);
        std::fs::write(out.join(format!("{name}.csv")), csv).unwrap();
        let p = json!({"plane": {"edge": edge, "r": [0.01, 0.03, 0.045, 0.06], "p": [k, 2 * k, 3 * k, 4 * k]}});
        std::fs::write(out.join(format!("{name}.json")), p.to_string()).unwrap();
    }
    let (all, series) = pieces(&out);
    std::fs::remove_dir_all(&out).unwrap();
    assert_eq!((all.len(), &series[0]), (3, &whole));
    assert_eq!(series[2], whole.iter().map(|x| 3.0 * x).collect::<Vec<_>>());
    let plane = answer(&all, -2.5);
    let p = list(&plane["p"]);
    assert!((over_jet(&edge, |i| p[i]) + 2.5).abs() < 1e-9);
    // evenly moved: the differences between the rings stay those of the mean piece
    assert!((p[1] - p[0] - 1.0).abs() < 1e-12 && (p[3] - p[2] - 1.0).abs() < 1e-12);
    assert_eq!(at(&[1.0, 2.0], &[10.0, 20.0], 1.5), 15.0);
    assert_eq!(
        (at(&[1.0, 2.0], &[10.0, 20.0], 0.0), at(&[1.0, 2.0], &[10.0, 20.0], 9.0)),
        (10.0, 20.0)
    );
}
