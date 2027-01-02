//! ADR 1785 (F-1730), S7: prints runs of today bit by bit. The hosted run compares the lines of the commit before the change with
//! those after it; bits differ between systems, so none are kept here.

use rcfd_reactor::flame::{solve, FlameOptions, Fresh, Model};
use rcfd_reactor::mech::{Mechanism, P_STD};
use rcfd_reactor::reactors::*;
use rcfd_reactor::transport::Transport;

mod f1730_runs;
use f1730_runs::*;

/// A number that changes with every bit of every value and with their order.
fn mark(v: impl IntoIterator<Item = f64>) -> u64 {
    v.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, x| {
        (h ^ x.to_bits()).wrapping_mul(0x100_0000_01b3)
    })
}

fn batch(name: &str, m: &Mechanism, kind: BatchKind, p: f64, y: &[f64], end: f64) {
    let r = run_batch(m, kind, Energy::Adiabatic, p, y, end, Tol::default(), Stop::EndTime).unwrap();
    let all = mark(r.state.iter().flatten().copied().chain(r.t.iter().copied()));
    println!(
        "S7 {name}: {} steps, end {:?} K, mark {all:x}",
        r.t.len() - 1,
        r.last()[0]
    );
}

#[test]
#[ignore = "prints lines for a comparison of two commits; ADR 1785 says how it is run"]
fn s7_runs_of_today() {
    let (Some(m), Some(c)) = (gri(), c3()) else { return };
    let (cv, cp) = (BatchKind::ConstantVolume, BatchKind::ConstantPressure);
    batch("methane, volume", &m, cv, 10.0 * P_STD, &state(&m, "CH4", 1400.0), 0.01);
    batch(
        "methane, pressure",
        &m,
        cp,
        10.0 * P_STD,
        &state(&m, "CH4", 1400.0),
        0.01,
    );
    batch("hydrogen, volume", &m, cv, P_STD, &state(&m, "H2", 1100.0), 0.001);
    batch(
        "propane, volume",
        &c,
        cv,
        8.0 * P_STD,
        &state(&c, "C3H8", 1300.0),
        0.002,
    );
    let fresh = state(&m, "CH4", 300.0);
    let spec = Psr {
        tau: 0.005,
        p: P_STD,
        t_in: 300.0,
        y_in: fresh[1..].to_vec(),
        energy: Energy::Adiabatic,
    };
    let mut guess = fresh.clone();
    guess[0] = 2000.0;
    let (y, ok) = psr_steady(&m, &spec, &guess, Tol::default()).unwrap();
    println!(
        "S7 stirred reactor: {ok}, {:?} K, mark {:x}",
        y[0],
        mark(y.iter().copied())
    );
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/gri-mech-30");
    let tran = std::fs::read_to_string(dir.join("berkeley-transport.dat")).unwrap();
    let fresh = Fresh {
        p: P_STD,
        t: 300.0,
        y: fresh[1..].to_vec(),
    };
    let model = Model::Mixture(Transport::from_text(&m, &tran).unwrap());
    let f = solve(&m, &model, &fresh, &FlameOptions::default()).unwrap();
    let all = mark(f.t.iter().chain(f.y.iter().flatten()).copied());
    println!("S7 flame: {:?} m/s, mark {all:x}", f.speed());
}
