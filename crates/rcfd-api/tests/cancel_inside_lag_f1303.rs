//! ADR 1384 (F-1303), A4: a cancel inside the pressure-lag estimate of a transient check stops it, and does not wait for
//! the estimate's end. The same on 1.5 million cells is in `crates/rcfd-mcp/tests/cancel_large_f1303.rs`.

use rcfd_api::cancel::{run, Token};
use rcfd_api::case::Case;
use rcfd_api::runctl::check_only;
use rcfd_api::sim::Simulation;
use std::time::{Duration, Instant};

/// The time step is long enough for SV301, so a check makes the whole estimate (ADR 1384 amendments 7 and 8).
const PISO: &str = r#"title = "f1303 transient cavity"
[mesh]
generator = "cavity_2d"
nx = 80
ny = 80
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
dt = 0.8
end_time = 1.0
"#;

#[test]
fn a4_a_cancel_inside_the_estimate_does_not_wait_for_it() {
    let case = Case::parse_toml(PISO).expect("the case parses");
    let sim = Simulation::new(&case).expect("the case builds");
    // the estimate a check makes (ADR 1384 amendment 6)
    let t0 = Instant::now();
    assert!(
        sim.pressure_lag_settled().is_some(),
        "the estimate is made for this case"
    );
    let estimate = t0.elapsed().as_secs_f64();
    drop(sim);
    let t0 = Instant::now();
    assert!(run(&Token::new(), || check_only(&case)).is_some());
    let mut whole = t0.elapsed().as_secs_f64();
    let (mut longest, mut stopped) = (0.0f64, 0);
    let (mut k, mut taken) = (0, 0);
    while k < 20 {
        let mut early = None;
        let token = Token::new();
        std::thread::scope(|s| {
            s.spawn(|| {
                std::thread::sleep(Duration::from_secs_f64(whole * k as f64 / 20.0));
                token.cancel();
            });
            let t0 = Instant::now();
            if run(&token, || check_only(&case)).is_none() {
                stopped += 1;
                longest = longest.max(token.since_cancel().expect("cancelled").as_secs_f64());
            } else {
                early = Some(t0.elapsed().as_secs_f64());
            }
        });
        // a check that ended before its cancel tells nothing about a stop: the same place again, three times at most
        // (ADR 1384 amendment 9)
        match early {
            Some(t) if taken < 3 => (whole, taken) = (t, taken + 1),
            _ => (k, taken) = (k + 1, 0),
        }
    }
    let limit = estimate / 4.0;
    let met = longest <= limit && stopped >= 10;
    println!(
        "A4: estimate {estimate:.3} s, whole check {whole:.3} s; {stopped} of 20 cancels stopped it (at least 10), the \
         longest after {:.0} ms (limit {:.0}): {}",
        longest * 1e3,
        limit * 1e3,
        if met { "met" } else { "MISSED" }
    );
    assert!(met);
}
