//! F-500 (ADR 0407): rotating modes of a cyclic sector at a harmonic index. Checks C1 to C3d, L1 to L3, P1 to P5, R1 and the
//! negative controls N1 to N3 of the registration.

mod common;
use common::same_bits;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cyclic::{modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{HarmonicSpeedModes, RotatingOptions, RotatingPart, RotatingSector, SpeedModes};
use rcfd_fem::{Constraint, FemError, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const NU: f64 = 0.3;
const N: usize = 12;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const MODES: usize = 4;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn le(&mut self, id: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{id}: {value:.3e} (limit {limit:.0e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{id}: {value:e} > {limit:e}"));
        }
    }
    fn holds(&mut self, id: &str, ok: bool, what: &str) {
        println!("{id}: {what}: {}", if ok { "holds" } else { "FAILS" });
        if !ok {
            self.failed.push(format!("{id}: {what}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "failed: {:?}", self.failed);
    }
}

fn alpha() -> f64 {
    2.0 * PI / N as f64
}

/// The disc sector D of ADR 0395 (`si_cyclic_harmonic.rs`), without its rim sets.
fn d_mesh() -> SolidMesh {
    let b = hex_box([0.25, 0.0, -0.1], [0.75, alpha(), 0.2], [3, 2, 1]).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

fn model_on(mesh: SolidMesh) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, NU, RHO, 0.0).unwrap())
        .unwrap();
    m
}

fn clamp(m: &mut SolidModel, set: &str) {
    for c in 0..3 {
        m.add_constraint(Constraint::displacement(set, c, 0.0)).unwrap();
    }
}

fn d_sector() -> SolidModel {
    let mut m = model_on(d_mesh());
    clamp(&mut m, "xmin");
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, [0.0; 3], N))
        .unwrap();
    m
}

fn equivalence_options(modes: usize) -> ModalOptions {
    let mut o = ModalOptions::new(modes).tolerance(1e-9);
    o.max_iterations = 400;
    o
}

fn options(modes: usize) -> RotatingOptions {
    RotatingOptions::new(modes).modal(equivalence_options(modes))
}

fn harmonic_modes(r: HarmonicSpeedModes, what: &str) -> HarmonicModes {
    match r {
        HarmonicSpeedModes::Modes(h) => *h,
        HarmonicSpeedModes::LossOfStiffness(l) => panic!("defective set-up: {what}: loss of stiffness {l:?}"),
    }
}

/// The rest modes of every index and `omega_ref`, the lowest sector frequency, rad/s.
fn rest(rs: &RotatingSector) -> (Vec<HarmonicModes>, f64) {
    let hs: Vec<HarmonicModes> = (0..=N / 2)
        .map(|k| harmonic_modes(rs.modes(k, 0.0).unwrap(), "rest"))
        .collect();
    let lmin = hs.iter().map(|h| h.values[0]).fold(f64::INFINITY, f64::min);
    (hs, lmin.sqrt())
}

// ------------------------------------------------------------------------------------------------------------ C1, C2, L3

// ------------------------------------------------------------------------------------------------------------ C3

#[test]
fn c3_zero_speed_bits_and_continuity() {
    let mut ch = Checks::new();
    let sector = d_sector();
    let rs = RotatingSector::new(&sector, &options(MODES)).unwrap();
    let (rest_modes, w_ref) = rest(&rs);
    for (k, h) in rest_modes.iter().enumerate() {
        let r = modal_analysis_harmonic(&sector, &[], k, &equivalence_options(MODES)).unwrap();
        let ok = same_bits(&h.eigenvalues, &r.eigenvalues)
            && same_bits(&h.values, &r.values)
            && same_bits(&h.frequencies, &r.frequencies)
            && same_bits(&h.pair_splits, &r.pair_splits)
            && same_bits(&h.residuals, &r.residuals)
            && h.modes.len() == r.modes.len()
            && h.modes
                .iter()
                .zip(&r.modes)
                .all(|(a, b)| same_bits(&a.cos, &b.cos) && same_bits(&a.sin, &b.sin))
            && h.iterations == r.iterations
            && h.shift.to_bits() == r.shift.to_bits()
            && h.unknowns == r.unknowns
            && h.multiplicity == r.multiplicity
            && *h == r;
        ch.holds(
            &format!("C3 k = {k}"),
            ok,
            "modes(k, 0) has the bits of modal_analysis_harmonic",
        );
    }
    // C3c: a tiny speed against rest.
    let w = 1e-6 * w_ref;
    let mut worst: f64 = 0.0;
    for (k, h0) in rest_modes.iter().enumerate() {
        let h = harmonic_modes(rs.modes(k, w).unwrap(), "C3c");
        for (a, b) in h.values.iter().zip(&h0.values) {
            worst = worst.max((a / b - 1.0).abs());
        }
    }
    ch.le("C3c 1e-6 omega_ref against rest", worst, 1e-8);
    // C3d: index 0 at speed against RotatingPart (ADR 0403) on the same sector.
    let w = 0.5 * w_ref;
    let h = harmonic_modes(rs.modes(0, w).unwrap(), "C3d");
    let part = RotatingPart::new(&sector, AXIS, [0.0; 3], &options(MODES)).unwrap();
    let r = match part.modes(w).unwrap() {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("C3d: {l:?}"),
    };
    println!("C3d: {:?} against {:?}", h.eigenvalues, r.eigenvalues);
    ch.holds(
        "C3d",
        same_bits(&h.eigenvalues, &r.eigenvalues),
        "index 0 at 0.5 omega_ref has the bits of RotatingPart::modes",
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ L1, L2

// ------------------------------------------------------------------------------------------------------------ P1 to P5

// ------------------------------------------------------------------------------------------------------------ P4

// ------------------------------------------------------------------------------------------------------------ R1

fn key_of(e: Option<FemError>, what: &str) -> &'static str {
    match e {
        Some(FemError::InvalidValue { key, reason }) => {
            println!("{what}: refused, key {key}: {reason}");
            key
        }
        other => panic!("{what}: expected InvalidValue, got {other:?}"),
    }
}

#[test]
fn r1_refusals() {
    let mut ch = Checks::new();
    let mut plain = model_on(d_mesh());
    clamp(&mut plain, "xmin");
    let k = key_of(
        RotatingSector::new(&plain, &options(MODES)).err(),
        "no cyclic constraint",
    );
    ch.holds(
        "R1 no cyclic",
        k == "cyclic",
        "a model without a cyclic constraint is refused",
    );
    let sector = d_sector();
    let rs = RotatingSector::new(&sector, &options(MODES)).unwrap();
    ch.holds(
        "R1 harmonic",
        key_of(rs.modes(7, 100.0).err(), "harmonic 7") == "harmonic",
        "harmonic above N/2",
    );
    ch.holds(
        "R1 speed",
        key_of(rs.modes(1, -1.0).err(), "speed -1") == "speed",
        "negative speed",
    );
    ch.holds(
        "R1 speed NaN",
        key_of(rs.modes(1, f64::NAN).err(), "speed NaN") == "speed",
        "NaN speed",
    );
    ch.holds(
        "R1 speeds",
        key_of(rs.campbell(&[0, 1], &[2.0, 1.0]).err(), "decreasing speeds") == "speeds",
        "decreasing speeds",
    );
    ch.holds(
        "R1 harmonics empty",
        key_of(rs.campbell(&[], &[1.0]).err(), "no harmonics") == "harmonics",
        "empty index list",
    );
    ch.holds(
        "R1 harmonics decreasing",
        key_of(rs.campbell(&[2, 1], &[1.0]).err(), "decreasing harmonics") == "harmonics",
        "decreasing index list",
    );
    ch.holds(
        "R1 harmonics above",
        key_of(rs.campbell(&[7], &[1.0]).err(), "harmonic 7 in the list") == "harmonics",
        "index above N/2",
    );
    let rs0 = RotatingSector::new(&sector, &options(0)).unwrap();
    ch.holds(
        "R1 modes",
        key_of(rs0.modes(1, 100.0).err(), "0 modes") == "modes",
        "0 modes",
    );
    ch.finish();
}
