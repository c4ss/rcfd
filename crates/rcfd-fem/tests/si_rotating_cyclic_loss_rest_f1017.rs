//! F-1017 (ADR 0914): checks of a rotating cyclic sector that see the loss count of a pair family (Q0 to Q3, control NQ)
//! and the zero-speed route at a non-zero shift (Z0, Z1, control NZ), on the disc sector D of ADR 0407
//! (`si_rotating_cyclic.rs`), whose helpers are copied here.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cyclic::{full_rotor, modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{HarmonicSpeedModes, RotatingOptions, RotatingPart, RotatingSector, SpeedModes};
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::Shift;
use rcfd_linalg::CsrMatrix;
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

/// The free sector F: D with only its cyclic constraint.
fn f_sector() -> SolidModel {
    let mut m = model_on(d_mesh());
    m.add_constraint(Constraint::cyclic("ymin", "ymax", AXIS, [0.0; 3], N))
        .unwrap();
    m
}

/// The clamped sector D (`xmin` clamped).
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

/// The options of both tests: spin softening on, stress stiffening off (ADR 0914, T-Q and T-Z).
fn options(modes: usize) -> RotatingOptions {
    RotatingOptions::new(modes)
        .modal(equivalence_options(modes))
        .stress_stiffening(false)
}

fn quad(a: &CsrMatrix, x: &[f64]) -> f64 {
    let mut y = vec![0.0; a.n];
    a.matvec(x, &mut y);
    x.iter().zip(&y).map(|(p, q)| p * q).sum()
}

fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn identical(h: &HarmonicModes, r: &HarmonicModes) -> bool {
    same_bits(&h.eigenvalues, &r.eigenvalues)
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
        && h.rigid_free == r.rigid_free
        && *h == *r
}

// ------------------------------------------------------------------------------------------------------------ Q0 to Q3, NQ

#[test]
fn q1_q3_pair_family_loss_count() {
    let mut ch = Checks::new();
    let sector = d_sector();
    let rs = RotatingSector::new(&sector, &options(MODES)).unwrap();
    let part = rs.part();
    // Omega_P: ADR 0407's loss speed restricted to the pair families k = 1 .. 5, spin softening only.
    let mut best: Option<(f64, usize)> = None;
    for k in 1..N / 2 {
        let h = modal_analysis_harmonic(&sector, &[], k, &equivalence_options(MODES)).unwrap();
        assert_eq!(h.multiplicity, 2, "defective set-up: index {k} is not a pair");
        for (i, phi) in h.modes.iter().enumerate() {
            let m = quad(part.mass(), &phi.cos) + quad(part.mass(), &phi.sin);
            let p = (quad(part.spin_softening(), &phi.cos) + quad(part.spin_softening(), &phi.sin)) / m;
            let l = h.eigenvalues[i];
            if p > 0.0 && best.map_or(true, |(v, _)| l / p < v) {
                best = Some((l / p, k));
            }
        }
    }
    let (v, k_p) = best.expect("defective set-up: no pair mode with p > 0");
    let w_p = (2.0 * v).sqrt();
    assert!(w_p.is_finite() && w_p > 0.0, "defective set-up: Omega_P = {w_p}");
    println!("Omega_P = {w_p:.9e} rad/s, k_P = {k_p}");
    let mut sum = 0usize;
    let mut halved = 0usize;
    let mut even = true;
    let mut q0 = false;
    let mut q1 = false;
    for k in 0..=N / 2 {
        match rs.modes(k, w_p).unwrap() {
            HarmonicSpeedModes::Modes(h) => {
                println!("Omega_P k = {k}: modes, f = {:?} Hz", h.frequencies);
            }
            HarmonicSpeedModes::LossOfStiffness(l) => {
                println!("Omega_P k = {k}: loss {l:?}");
                let neg = l
                    .loss
                    .negative
                    .expect("defective set-up: a zero pivot at Omega_P (no count)");
                sum += neg;
                halved += if l.multiplicity == 2 { neg / 2 } else { neg };
                if (1..N / 2).contains(&k) && neg % 2 != 0 {
                    even = false;
                }
                if k == k_p {
                    q0 = l.harmonic == k_p && l.multiplicity == 2 && l.loss.speed.to_bits() == w_p.to_bits();
                    q1 = neg >= 2 && neg % 2 == 0;
                }
            }
        }
    }
    ch.holds(
        "Q0",
        (1..N / 2).contains(&k_p) && q0,
        "index k_P (a pair) reports a loss of stiffness with its index, multiplicity 2 and the speed's bits",
    );
    ch.holds("Q1", q1, "the count of index k_P is even and at least 2");
    let rotor = full_rotor(&sector).unwrap();
    let mut full = model_on(rotor.mesh().clone());
    clamp(&mut full, "xmin");
    let fp = RotatingPart::new(&full, AXIS, [0.0; 3], &options(MODES)).unwrap();
    let full_neg = match fp.modes(w_p).unwrap() {
        SpeedModes::LossOfStiffness(l) => l.negative,
        SpeedModes::Modes(_) => Some(0),
    };
    println!("Q2: full rotor negative count {full_neg:?}, sum over the indices {sum}, halved pair counts {halved}");
    assert!(
        full_neg.is_some(),
        "defective set-up: a zero pivot of the full rotor at Omega_P"
    );
    ch.holds(
        "Q2",
        full_neg == Some(sum),
        "full negative count = sum of the index counts",
    );
    ch.holds("Q3", even, "every pair count is even");
    ch.holds(
        "NQ",
        full_neg != Some(halved),
        "the sum with the pair counts halved differs from the full count",
    );
    ch.finish();
}

// ------------------------------------------------------------------------------------------------------------ Z0, Z1, NZ

#[test]
fn z0_z1_free_sector_rest_bits_at_automatic_shift() {
    let mut ch = Checks::new();
    let free = f_sector();
    let rs = RotatingSector::new(&free, &options(MODES)).unwrap();
    let reference: Vec<HarmonicModes> = (0..=N / 2)
        .map(|k| {
            modal_analysis_harmonic(&free, &[], k, &equivalence_options(MODES))
                .unwrap_or_else(|e| panic!("defective set-up: modal_analysis_harmonic of F at k = {k}: {e}"))
        })
        .collect();
    for r in &reference {
        println!(
            "F rest k = {}: shift {:e}, rigid_free {}, eigenvalues {:?}, iterations {}",
            r.harmonic, r.shift, r.rigid_free, r.eigenvalues, r.iterations
        );
    }
    ch.holds(
        "Z0",
        reference[0].shift != 0.0,
        "the automatic shift of F at k = 0 is non-zero",
    );
    for (k, r) in reference.iter().enumerate() {
        let ok = match rs.modes(k, 0.0) {
            Ok(HarmonicSpeedModes::Modes(h)) => identical(&h, r),
            Ok(HarmonicSpeedModes::LossOfStiffness(l)) => {
                println!("Z1 k = {k}: loss {l:?}");
                false
            }
            Err(e) => {
                println!("Z1 k = {k}: error {e}");
                false
            }
        };
        ch.holds(
            &format!("Z1 k = {k}"),
            ok,
            "modes(k, 0) of F has the bits of modal_analysis_harmonic",
        );
    }
    // NZ: the general path's shift, Shift::Value(0), at k = 0 on F.
    let nz = match modal_analysis_harmonic(&free, &[], 0, &equivalence_options(MODES).shift(Shift::Value(0.0))) {
        Ok(h) => {
            println!(
                "NZ: shift {:e}, rigid_free {}, eigenvalues {:?}",
                h.shift, h.rigid_free, h.eigenvalues
            );
            !identical(&h, &reference[0])
        }
        Err(e) => {
            println!("NZ: error {e}");
            true
        }
    };
    ch.holds(
        "NZ",
        nz,
        "at k = 0 the explicit shift 0 does not give the bits of the automatic shift",
    );
    ch.finish();
}
