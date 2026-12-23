//! ADR 1370 amendment 3 (F-1281): M9, a cancel between the phases of the check of a transient case stops it before the
//! pressure-lag estimate; G2, the longest gap between two points on that path, recorded.

use rcfd_api::cancel::{run, Token};
use rcfd_api::case::Case;
use rcfd_api::runctl::check_only;
use rcfd_api::sim::Simulation;
use std::time::{Duration, Instant};

const PISO: &str = r#"title = "f1281 transient cavity"
[mesh]
generator = "cavity_2d"
nx = 160
ny = 160
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "piso"
time_advance = "iterative"
n_correctors = 2
corrector_control = "fixed"
pressure_lag_check = "warn"
dt = 0.002
end_time = 1.0
"#;

fn timed<T>(f: impl FnOnce() -> T) -> (f64, T) {
    let t0 = Instant::now();
    let v = f();
    (t0.elapsed().as_secs_f64(), v)
}

/// The check with a cancel `at` seconds after its start: whether it answered, when it ended, and the time from the
/// cancel to its end (`None`: the cancel came too late).
fn cancelled(case: &Case, at: f64) -> (bool, f64, Option<f64>) {
    let token = Token::new();
    std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(Duration::from_secs_f64(at));
            token.cancel();
        });
        let (end, answer) = timed(|| run(&token, || check_only(case)));
        (answer.is_some(), end, token.since_cancel().map(|d| d.as_secs_f64()))
    })
}

#[test]
fn m9_a_cancel_between_the_phases_of_a_transient_check() {
    let case = Case::parse_toml(PISO).expect("the case parses");
    let (s, sim) = timed(|| Simulation::new(&case).expect("the case builds"));
    let (e, lag) = timed(|| sim.pressure_lag_preflight());
    assert!(lag.is_some(), "the estimate is made for this case");
    drop(sim);
    let (t, whole) = timed(|| run(&Token::new(), || check_only(&case)));
    assert!(whole.is_some(), "an uncancelled check answers");

    let (answered, end, _) = cancelled(&case, 0.3 * s);
    let limit = s + 0.5 * e;
    let met = !answered && end < limit;
    println!(
        "M9: build {s:.3} s, estimate {e:.3} s, whole check {t:.3} s; cancelled at {:.3} s: answered {answered}, ended at \
         {end:.3} s (limit {limit:.3}): {}",
        0.3 * s,
        if met { "met" } else { "MISSED" }
    );

    let (mut longest, mut at, mut late) = (0.0f64, 0.0, 0);
    for k in 0..20 {
        let d = t * k as f64 / 20.0;
        match cancelled(&case, d) {
            (false, _, Some(gap)) if gap > longest => (longest, at) = (gap, d),
            (true, ..) => late += 1,
            _ => {}
        }
    }
    println!(
        "G2: the longest stop of 20 cancels {:.0} ms, for the one at {at:.3} s; the longest gap is at most {:.0} ms more; \
         {late} came after the answer (recorded, no limit)",
        longest * 1e3,
        t / 20.0 * 1e3
    );
    assert!(met);
}
