//! ADR 1689 (F-1604): the flat flame against speeds that others computed with the same mechanism, GRI-Mech 3.0. The limit
//! was registered before any run. K1 and K2 need GRI-Mech 3.0 (`validation-data/fetch.py fetch gri-mech-30`) and skip
//! without it.

use rcfd_reactor::flame::*;
use rcfd_reactor::flame_table::fresh_mixture;
use rcfd_reactor::mech::{Mechanism, P_STD};
use rcfd_reactor::toy;
use rcfd_reactor::transport::Transport;
use std::path::PathBuf;

#[path = "../../rcfd-io/tests/data_gate/mod.rs"]
mod data_gate;

const FUEL: [(&str, f64); 1] = [("CH4", 1.0)];
const AIR: [(&str, f64); 2] = [("O2", 0.21), ("N2", 0.79)];

/// The curve is steep: 0.007 in the ratio moves the speed by the whole limit of K1. By hand from CH4 + 2 O2.
#[test]
fn k0_the_mixture_has_the_asked_ratio() {
    let text = "ELEMENTS C H O N END\nSPECIES CH4 O2 CO2 H2O N2 END\nREACTIONS\nCH4 + 2O2 => CO2 + 2H2O  2.0E14 0.0 30000.0\nEND\n";
    let e = [
        ("CH4", vec![("C", 1.0), ("H", 4.0)], 6.0, 0.0, 4.0),
        ("O2", vec![("O", 2.0)], 4.0, 0.0, 4.0),
        ("CO2", vec![("C", 1.0), ("O", 2.0)], 6.0, 0.0, 4.0),
        ("H2O", vec![("H", 2.0), ("O", 1.0)], 5.0, -48000.0, 4.0),
        ("N2", vec![("N", 2.0)], 3.9, 0.0, 4.0),
    ];
    let mech = Mechanism::from_chemkin(text, Some(&toy::thermo_text(&e))).expect("one-step mechanism");
    for phi in [0.8, 1.2, 1.4, 1.45] {
        let x = mech.y_to_x(&fresh_mixture(&mech, &FUEL, &AIR, 1e5, 300.0, phi, 0.0).unwrap().y);
        let (fuel, n2) = (x[0] / x[1] / (phi / 2.0) - 1.0, x[4] / x[1] / (79.0 / 21.0) - 1.0);
        println!("K0 ratio {phi}: relative error of CH4/O2 {fuel:e}, of N2/O2 {n2:e}");
        assert!(fuel.abs() <= 1e-9 && n2.abs() <= 1e-9, "ratio {phi}: {fuel:e}, {n2:e}");
    }
}

/// Speed in cm/s at 300 K, or `None` without the files.
fn gri_speed(p: f64, phi: f64) -> Option<f64> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../validation-data/data/gri-mech-30");
    let read = |f: &str| std::fs::read_to_string(d.join(f)).ok();
    let files = read("berkeley-grimech30.dat")
        .zip(read("berkeley-thermo30.dat"))
        .zip(read("berkeley-transport.dat"));
    let ((mech, thermo), tr) = files.or_else(|| data_gate::missing("GRI-Mech 3.0"))?;
    let mech = Mechanism::from_chemkin(&mech, Some(&thermo)).expect("GRI-Mech 3.0");
    let model = Model::Mixture(Transport::from_text(&mech, &tr).expect("GRI-Mech 3.0 transport"));
    let fresh = fresh_mixture(&mech, &FUEL, &AIR, p, 300.0, phi, 0.0).unwrap();
    let f = solve(&mech, &model, &fresh, &FlameOptions::default()).unwrap();
    Some(100.0 * f.speed())
}

/// Cantera in Langer and others (2018), Fig. 1: 1.0 bar, 300 K, mixture-averaged, no thermal diffusion; read to 0.02 cm/s.
fn against_cantera(phi: f64, theirs: f64) {
    const LIMIT: f64 = 0.45;
    let Some(s) = gri_speed(1e5, phi) else { return };
    let d = s - theirs;
    println!("K1 ratio {phi}: {s} cm/s, Cantera {theirs}, difference {d}, limit {LIMIT}");
    assert!(d.abs() <= LIMIT, "ratio {phi}: {s} cm/s against {theirs} +- {LIMIT}");
}

#[test]
#[ignore = "ADR 1689: waits for its one registered run"]
fn k1_ratio_0_8() {
    against_cantera(0.8, 26.86);
}

#[test]
#[ignore = "ADR 1689: waits for its one registered run"]
fn k1_ratio_1_2() {
    against_cantera(1.2, 32.85);
}

#[test]
#[ignore = "ADR 1689: waits for its one registered run"]
fn k1_ratio_1_4() {
    against_cantera(1.4, 13.67);
}

#[test]
#[ignore = "ADR 1689: waits for its one registered run"]
fn k1_ratio_1_45() {
    against_cantera(1.45, 11.44);
}

/// Speeds computed by the authors of GRI-Mech 3.0 (targets F2, F1, F3). They state no uncertainty, so there is no limit.
#[test]
#[ignore = "ADR 1689: reports three differences without a limit; waits for its one registered run"]
fn k2_differences_from_the_authors_of_the_mechanism() {
    for (phi, theirs) in [(1.43, 12.46), (0.98, 37.92), (0.67, 16.94)] {
        let Some(s) = gri_speed(P_STD, phi) else { return };
        println!("K2 ratio {phi}: {s} cm/s, authors {theirs}, difference {}", s - theirs);
    }
}
