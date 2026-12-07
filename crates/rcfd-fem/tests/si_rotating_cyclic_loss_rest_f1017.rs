//! F-1017 (ADR 0914): checks of a rotating cyclic sector that see the loss count of a pair family (Q0 to Q3, control NQ)
//! and the zero-speed route at a non-zero shift (Z0, Z1, control NZ), on the disc sector D of ADR 0407
//! (`si_rotating_cyclic.rs`), whose helpers are copied here.

mod common;
use common::same_bits;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::cyclic::{modal_analysis_harmonic, HarmonicModes};
use rcfd_fem::hex20::upgrade_to_hex20_mapped;
use rcfd_fem::modal::ModalOptions;
use rcfd_fem::rotating::{HarmonicSpeedModes, RotatingOptions, RotatingSector};
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::Shift;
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

/// The free sector F: D with only its cyclic constraint.
fn f_sector() -> SolidModel {
    let mut m = model_on(d_mesh());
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
