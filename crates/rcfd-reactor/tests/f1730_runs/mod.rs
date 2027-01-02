//! Mechanisms and states of ADR 1785 (F-1730). Nothing here is downloaded: a check without its files says so and skips.
#![allow(dead_code)]

use rcfd_reactor::flame_table::fresh_mixture;
use rcfd_reactor::mech::{Mechanism, P_STD};
use std::path::PathBuf;

#[path = "../../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

pub fn load(name: &str, dir: &str, kinetics: &str, thermo: &str) -> Option<Mechanism> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../validation-data/data")
        .join(dir);
    let read = |f: &str| {
        let bytes = std::fs::read(d.join(f)).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    };
    let (k, t) = read(kinetics).zip(read(thermo)).or_else(|| data_gate::missing(name))?;
    Some(Mechanism::from_chemkin(&k, Some(&t)).expect(name))
}

pub fn gri() -> Option<Mechanism> {
    load(
        "GRI-Mech 3.0",
        "gri-mech-30",
        "berkeley-grimech30.dat",
        "berkeley-thermo30.dat",
    )
}

pub fn c3() -> Option<Mechanism> {
    let (k, t) = ("C3MechCoreV4.2.0_IC.MECH", "C3MechCoreV4.2.0.THERM");
    load("C3MechCore 4.2.0", "f1683-c3mechcore", k, t)
}

/// `[T, Y]` of fuel and air at ratio 1.0.
pub fn state(m: &Mechanism, fuel: &str, t: f64) -> Vec<f64> {
    let f = fresh_mixture(m, &[(fuel, 1.0)], &[("O2", 0.21), ("N2", 0.79)], P_STD, t, 1.0, 0.0).unwrap();
    std::iter::once(t).chain(f.y).collect()
}
