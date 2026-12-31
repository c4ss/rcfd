//! The flames of ADR 1776 that are calculated with GRI-Mech 3.0 (F-1691).

use rcfd_reactor::flame::*;
use rcfd_reactor::flame_table::fresh_mixture;
use rcfd_reactor::mech::{Mechanism, P_STD};
use rcfd_reactor::transport::Transport;
use std::path::PathBuf;

#[path = "../../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

/// Fuel, pressure in atm, temperature of the fresh gas in K, equivalence ratio.
pub const STATES: [(&str, f64, f64, f64); 13] = [
    ("CH4", 1.0, 300.0, 0.7),
    ("CH4", 1.0, 300.0, 0.8),
    ("CH4", 1.0, 300.0, 1.0),
    ("CH4", 1.0, 300.0, 1.2),
    ("CH4", 1.0, 300.0, 1.4),
    ("CH4", 5.0, 300.0, 1.0),
    ("CH4", 10.0, 300.0, 1.0),
    ("CH4", 1.0, 500.0, 1.0),
    ("H2", 1.0, 300.0, 0.6),
    ("H2", 1.0, 300.0, 1.0),
    ("H2", 1.0, 300.0, 1.4),
    ("H2", 5.0, 300.0, 1.0),
    ("C3H8", 1.0, 300.0, 1.0),
];

pub fn gri() -> Option<(Mechanism, Model)> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/gri-mech-30");
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
    let files = read("berkeley-grimech30.dat")
        .zip(read("berkeley-thermo30.dat"))
        .zip(read("berkeley-transport.dat"));
    let ((kin, thermo), tran) = files.or_else(|| data_gate::missing("GRI-Mech 3.0"))?;
    let m = Mechanism::from_chemkin(&kin, Some(&thermo)).unwrap();
    let model = Model::Mixture(Transport::from_text(&m, &tran).unwrap());
    Some((m, model))
}

pub fn fresh(m: &Mechanism, (fuel, atm, t, phi): (&str, f64, f64, f64)) -> Fresh {
    fresh_mixture(
        m,
        &[(fuel, 1.0)],
        &[("O2", 0.21), ("N2", 0.79)],
        atm * P_STD,
        t,
        phi,
        0.0,
    )
    .unwrap()
}
