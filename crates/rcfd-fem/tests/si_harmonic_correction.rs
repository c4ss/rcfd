//! F-491 (ADR 0400): static correction of the harmonic response for free bodies (inertia relief), on the transformation
//! path and with a pre-stressed basis. Checks A1 to A5, C1 to C9 and the negative controls N1 to N5 of the registration
//! (A6, the bits of ADR 0391, is the scratch probe B1).

mod common;
use common::refused_with;
use rcfd_fem::builders::hex_box;
use rcfd_fem::geometric::Prestress;
use rcfd_fem::harmonic::{HarmonicOptions, HarmonicSolver, ModalBasis};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::{Constraint, ElasticSupport, LinearTerm, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;

const E_MOD: f64 = 2e11;
const RHO: f64 = 7850.0;
const B: f64 = 0.04;
const KAPPA: f64 = 0.25;

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn steel() -> Material {
    Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap()
}

fn options10() -> ModalOptions {
    ModalOptions::new(10)
        .tolerance(1e-12)
        .residual_test(ResidualTest::Backward)
}

// ------------------------------------------------------------------------------------------------------- the bars

/// FF: the free-free bar of 40 Hex8 (transverse components fixed everywhere, the axis free).
fn ff_model() -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, B, B], [40, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m
}

/// KS: FF on an end spring `k = kappa E A / L` at `xmin` (k/4 on each of the four nodes).
fn ks_model() -> SolidModel {
    let mut m = ff_model();
    let k = KAPPA * E_MOD * B * B / 1.0;
    m.add_support(ElasticSupport::nodal_spring("xmin", 0, k / 4.0)).unwrap();
    m
}

// ------------------------------------------------------------------------------------- FF: A1, A2, C1-C3, N1, N5

// ------------------------------------------------------------------------------------------ KS: A3, C4, C8, N2

// ------------------------------------------------------------------------------------------------ KSP: A4, N3

// ------------------------------------------------------------------------------------------- CP: A5, C5, N4

// ------------------------------------------------------------------------------------------------- SF: C6; C7

// --------------------------------------------------------------------------------------------------------- C9

#[test]
fn c9_refusals() {
    let mut ch = Checks::new();
    let key = "static correction";
    let ff = ff_model();
    let ff_modal = modal_analysis(&ff, &options10()).unwrap();
    let ff_basis = ModalBasis::from_result(&ff_modal).unwrap();
    let elastic_only = ModalBasis::new(
        ff_basis.eigenvalues()[1..].to_vec(),
        ff_basis.modes()[1..].to_vec(),
        ff_basis.dofs().clone(),
    )
    .unwrap();
    let (ok, d) = refused_with(HarmonicSolver::new(&ff, elastic_only, &HarmonicOptions::default()), key);
    ch.holds("C9 FF without its rigid mode", ok, &d);
    let p = Prestress::uniform(&ff, [1e6, 0.0, 0.0, 0.0, 0.0, 0.0]).unwrap();
    let (ok, d) = refused_with(
        HarmonicSolver::new(&ff, ff_basis.clone(), &HarmonicOptions::default().prestress(p)),
        key,
    );
    ch.holds("C9 FF with a pre-stress", ok, &d);
    let tip_nodes = ff.mesh().node_set("xmax").unwrap().to_vec();
    let mut tied = ff.clone();
    tied.add_constraint(Constraint::linear(
        vec![
            LinearTerm::new(tip_nodes[0], 0, 1.0),
            LinearTerm::new(tip_nodes[1], 0, -1.0),
        ],
        0.0,
    ))
    .unwrap();
    let (ok, d) = refused_with(
        HarmonicSolver::new(&tied, ff_basis.clone(), &HarmonicOptions::default()),
        key,
    );
    ch.holds("C9 FF with a Linear tie (transformation path, free axis)", ok, &d);
    let ks = ks_model();
    let ks_modal = modal_analysis(&ks, &options10()).unwrap();
    let ks_basis = ModalBasis::from_result(&ks_modal).unwrap();
    let mut eig = ks_basis.eigenvalues().to_vec();
    eig[0] = -1.0;
    let negative = ModalBasis::new(eig, ks_basis.modes().to_vec(), ks_basis.dofs().clone()).unwrap();
    let (ok, d) = refused_with(HarmonicSolver::new(&ks, negative, &HarmonicOptions::default()), key);
    ch.holds("C9 KS with an eigenvalue -1", ok, &d);
    let mut valued = ks.clone();
    valued
        .add_constraint(Constraint::linear(
            vec![
                LinearTerm::new(tip_nodes[0], 0, 1.0),
                LinearTerm::new(tip_nodes[1], 0, -1.0),
            ],
            1e-3,
        ))
        .unwrap();
    let (ok, d) = refused_with(HarmonicSolver::new(&valued, ks_basis, &HarmonicOptions::default()), key);
    ch.holds("C9 KS with a non-zero Linear value", ok, &d);
    ch.finish();
}
