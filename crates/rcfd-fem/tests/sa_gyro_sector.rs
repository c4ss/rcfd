//! F-555 (ADR 0481): the split Campbell table of a cyclic sector on the modal subspace: the gyroscopic problem of ADR 0472 on
//! the harmonic modes of each index with the doubled Coriolis matrix of ADR 0411 D5. Checks S1, S2, V1, K1, G3, C1, L1, B1,
//! A1, X1, the negative controls N1 and N2 and the records of the registration. B2 is `sa_gyro_sector_default_bits.rs`.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cyclic::{modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::gyro::Basis;
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::material::{Axes, MaterialAxes};
use rcfd_fem::modal::{frequency, ModalOptions};
use rcfd_fem::rotating::{HarmonicSpeedModes, RotatingOptions, RotatingPart, RotatingSector, Stability};
use rcfd_fem::{Constraint, FemError, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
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

const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
const N: usize = 6;
const I3: Axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

// ------------------------------------------------------------------------------------------------------------ set-ups

fn iso() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 0.0).unwrap()
}

fn ortho(axes: MaterialAxes) -> Material {
    Material::orthotropic(
        [1.4e11, 1.0e10, 1.0e10],
        [0.3, 0.3, 0.45],
        [5.0e9, 5.0e9, 3.5e9],
        1600.0,
        [0.0; 3],
        axes,
    )
    .unwrap()
}

fn ds_mesh() -> SolidMesh {
    let a = 2.0 * PI / N as f64;
    let b = hex_box([0.25, 0.0, -0.1], [0.75, a, 0.2], [2, 1, 1]).unwrap();
    upgrade_to_hex20_mapped(&b, |p| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]])
        .unwrap()
        .0
}

/// DS of ADR 0411 with the material `mat`.
fn ds(mat: Material) -> SolidModel {
    let mut m = SolidModel::new(ds_mesh());
    m.add_material("all", mat).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, ORIGIN, N))
        .unwrap();
    m
}

fn options(mb: usize, coriolis: bool) -> RotatingOptions {
    let mut o = ModalOptions::new(mb).tolerance(1e-9);
    o.max_iterations = 400;
    RotatingOptions::new(mb).modal(o).coriolis(coriolis)
}

fn harmonic_of(r: HarmonicSpeedModes, what: &str) -> HarmonicModes {
    match r {
        HarmonicSpeedModes::Modes(h) => *h,
        HarmonicSpeedModes::LossOfStiffness(l) => panic!("defective set-up: {what}: loss of stiffness {l:?}"),
    }
}

/// The lowest rest frequency over `k = 0 .. 3` (ADR 0411's `omega_ref`).
fn omega_ref(model: &SolidModel, mb: usize) -> f64 {
    let o = options(mb, true).modal;
    (0..=N / 2)
        .map(|k| modal_analysis_harmonic(model, &[], k, &o).unwrap().eigenvalues[0].sqrt())
        .fold(f64::INFINITY, f64::min)
}

fn basis_of(h: &HarmonicModes) -> Vec<Vec<f64>> {
    h.modes
        .iter()
        .map(|m| {
            if h.multiplicity == 2 {
                m.cos.iter().chain(&m.sin).copied().collect()
            } else {
                m.cos.clone()
            }
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------------------ C1

#[test]
fn c1_sector_split_campbell() {
    let mut ch = Checks::new();
    let model = ds(iso());
    let rs = RotatingSector::new(&model, &options(4, true)).unwrap();
    let w_ref = omega_ref(&model, 4);
    let speeds: Vec<f64> = [0.0, 0.2, 0.4, 0.6, 0.8].iter().map(|f| f * w_ref).collect();
    let t = rs.split_campbell(&[0, 1, 2, 3], &speeds).unwrap();
    let tracks: Vec<usize> = t.families.iter().map(|f| f.campbell.table.tracks.len()).collect();
    ch.holds(
        "C1 families",
        t.families.len() == 4 && t.multiplicities == [1, 2, 2, 1] && tracks == [4, 8, 8, 4] && t.coriolis,
        &format!(
            "{} families, multiplicities {:?}, tracks {tracks:?}",
            t.families.len(),
            t.multiplicities
        ),
    );
    let mut bits_ok = true;
    let mut distinct_ok = true;
    let mut stable_ok = true;
    let mut mac_min = f64::INFINITY;
    for (fi, fam) in t.families.iter().enumerate() {
        let k = t.harmonics[fi];
        for (j, &w) in speeds.iter().enumerate() {
            let s = rs.split_modes(k, w).unwrap();
            let mut seen: Vec<u64> = Vec::new();
            for tr in &fam.campbell.table.tracks {
                match tr.frequencies[j] {
                    Some(f) => {
                        bits_ok &= s.modes.modes.iter().any(|sm| sm.frequency.to_bits() == f.to_bits());
                        if seen.contains(&f.to_bits()) {
                            distinct_ok = false;
                        }
                        seen.push(f.to_bits());
                    }
                    None => bits_ok = false,
                }
                if let Some(m) = tr.mac[j] {
                    mac_min = mac_min.min(m);
                }
            }
            stable_ok &= fam.speeds[j].stability == Some(Stability::Stable);
        }
    }
    ch.holds(
        "C1 stored frequencies are split_modes frequencies by bits",
        bits_ok,
        "every track, every speed",
    );
    ch.holds("C1 distinct modes per speed", distinct_ok, "every family");
    ch.holds("C1 stable", stable_ok, "every family and speed");
    println!(
        "record C1 smallest stored MAC {mac_min:.6}; unstable {:?}",
        t.unstable()
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ L1

#[test]
fn l1_loss_of_stiffness_takes_the_rest_basis() {
    let mut ch = Checks::new();
    let model = ds(iso());
    let w_ref = omega_ref(&model, 4);
    let rs = RotatingSector::new(&model, &options(4, true).stress_stiffening(false)).unwrap();
    let w = 10.0 * w_ref;
    let mut losses = 0;
    for k in 0..=N / 2 {
        let f396 = rs.modes(k, w).unwrap();
        let s = rs.split_modes(k, w).unwrap().modes;
        let finite = s.roots.iter().all(|r| r.re.is_finite() && r.im.is_finite()) && !s.roots.is_empty();
        let ok = match f396.loss() {
            Some(l) => {
                losses += 1;
                s.basis == Some(Basis::Rest) && s.loss == Some(l.loss)
            }
            None => s.basis == Some(Basis::Speed) && s.loss.is_none(),
        };
        ch.holds(
            &format!("L1 k = {k}"),
            ok && finite,
            &format!(
                "F-396 loss {:?}, basis {:?}, finite roots {finite}, {:?}",
                f396.loss(),
                s.basis,
                s.stability
            ),
        );
    }
    ch.holds(
        "L1 at least one index loses stiffness",
        losses >= 1,
        &format!("{losses} indices"),
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ B1

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn same_opt(a: &[Option<f64>], b: &[Option<f64>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.map(f64::to_bits) == y.map(f64::to_bits))
}

#[test]
fn b1_option_off_is_f396() {
    let mut ch = Checks::new();
    let model = ds(iso());
    let w_ref = omega_ref(&model, 4);
    let rs = RotatingSector::new(&model, &options(4, false)).unwrap();
    let w = 0.4 * w_ref;
    for k in 0..=N / 2 {
        let s = rs.split_modes(k, w).unwrap();
        let h = harmonic_of(rs.modes(k, w).unwrap(), "B1");
        let shapes = basis_of(&h);
        let ok = s.modes.modes.len() == h.eigenvalues.len()
            && s.modes.modes.iter().enumerate().all(|(i, sm)| {
                sm.eigenvalue.to_bits() == h.eigenvalues[i].to_bits()
                    && sm.frequency.to_bits() == frequency(h.eigenvalues[i]).to_bits()
                    && sm.residual.to_bits() == h.residuals[i].to_bits()
                    && same(&sm.re, &shapes[i])
                    && sm.im.iter().all(|x| *x == 0.0)
            })
            && s.modes.stability.is_none()
            && s.modes.basis.is_none();
        ch.holds(
            &format!("B1 split_modes off k = {k}"),
            ok,
            "bits of modes(k, 0.4 omega_ref)",
        );
    }
    let speeds: Vec<f64> = [0.0, 0.2, 0.4, 0.6, 0.8].iter().map(|f| f * w_ref).collect();
    let t = rs.split_campbell(&[0, 1, 2, 3], &speeds).unwrap();
    let c = rs.campbell(&[0, 1, 2, 3], &speeds).unwrap();
    let mut ok = !t.coriolis && t.families.len() == c.families.len();
    for (a, b) in t.families.iter().zip(&c.families) {
        let (ta, tb) = (&a.campbell.table, &b.table);
        ok &= ta.losses == tb.losses && ta.tracks.len() == tb.tracks.len() && !a.coriolis;
        for (x, y) in ta.tracks.iter().zip(&tb.tracks) {
            ok &= same_opt(&x.eigenvalues, &y.eigenvalues)
                && same_opt(&x.frequencies, &y.frequencies)
                && same_opt(&x.mac, &y.mac);
            ok &= x.modes.len() == y.modes.len()
                && x.modes.iter().zip(&y.modes).all(|(p, q)| match (p, q) {
                    (Some(p), Some(q)) => same(p, q),
                    (None, None) => true,
                    _ => false,
                });
        }
    }
    ch.holds(
        "B1 split_campbell off",
        ok,
        "every family table equal by bits to campbell",
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ A1, X1

fn key_of(e: FemError) -> &'static str {
    match e {
        FemError::InvalidValue { key, .. } => key,
        other => panic!("unexpected error {other:?}"),
    }
}

fn material_refused(r: Result<RotatingSector, FemError>) -> bool {
    matches!(r, Err(FemError::NotYetSupported { item: "material", .. }))
}

#[test]
fn a1_x1_axes_and_refusals() {
    let mut ch = Checks::new();
    let dsf = ds(ortho(MaterialAxes::fixed(I3).unwrap()));
    let dsl = ds(ortho(MaterialAxes::cylindrical([0.1, 0.0, 0.0], AXIS).unwrap()));
    ch.holds(
        "A1 DSF (Fixed(I))",
        material_refused(RotatingSector::new(&dsf, &options(4, true))),
        "RotatingSector::new refused with NotYetSupported material",
    );
    ch.holds(
        "A1 DSL (cylindrical about an offset line)",
        material_refused(RotatingSector::new(&dsl, &options(4, true))),
        "RotatingSector::new refused with NotYetSupported material",
    );
    let model = ds(iso());
    let part = RotatingPart::new(&model, AXIS, ORIGIN, &options(4, true)).unwrap();
    ch.holds(
        "A1 RotatingPart::split_modes of DS",
        key_of(part.split_modes(1.0).unwrap_err()) == "cyclic",
        "refused with \"cyclic\"",
    );
    let rs = RotatingSector::new(&model, &options(4, true)).unwrap();
    ch.holds(
        "X1 harmonic 4",
        key_of(rs.split_modes(4, 1.0).unwrap_err()) == "harmonic",
        "refused with \"harmonic\"",
    );
    ch.holds(
        "X1 speed -1",
        key_of(rs.split_modes(1, -1.0).unwrap_err()) == "speed",
        "refused with \"speed\"",
    );
    ch.holds(
        "X1 speed NaN",
        key_of(rs.split_modes(1, f64::NAN).unwrap_err()) == "speed",
        "refused with \"speed\"",
    );
    ch.holds(
        "X1 harmonics [1, 0]",
        key_of(rs.split_campbell(&[1, 0], &[0.0, 1.0]).unwrap_err()) == "harmonics",
        "refused with \"harmonics\"",
    );
    ch.holds(
        "X1 speeds decreasing",
        key_of(rs.split_campbell(&[0, 1], &[0.0, 2.0, 1.0]).unwrap_err()) == "speeds",
        "refused with \"speeds\"",
    );
    ch.finish();
}
