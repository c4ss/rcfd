//! F-1204 (ADR 1337): the comparison of ADR 1119 (F-971) made again on solids whose elements have the same length over thickness at every
//! slenderness: the in-plane frequencies of a rotating cantilever, Table 1 Case B of Banerjee and Kennedy (2014), by the solid solver at
//! rest and at speed. The set-up is that of `si_rotating_published_beam_f971.rs` but for the number of elements along the beam.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::modal::{ModalOptions, ModalResult};
use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use rcfd_linalg::CsrMatrix;

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const AXIS: Vec3 = [0.0, 0.0, 1.0];
const ORIGIN: Vec3 = [0.0; 3];
/// `nu = Omega L^2 sqrt(rho A/(EI)) = sigma eta` of the four speeds of Table 1 used (ADR 1119 D1), `eta` = 0, 0.02, 0.05, 0.1.
const ETA: [f64; 4] = [0.0, 0.02, 0.05, 0.1];
const SIGMA_TABLE: f64 = 100.0;
/// Half a unit of the fifth printed decimal of `lambda`, times `sigma` = 100 (ADR 1119 D4).
const BAND: f64 = 5e-4;

/// Case B `lambda_i` of Table 1 at `eta`, from the CSV.
fn table(eta: f64, i: usize) -> f64 {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation-data/reference/f971_banerjee_kennedy_2014_table1.csv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("eta"))
        .map(|l| l.split(',').map(|v| v.parse::<f64>().unwrap()).collect::<Vec<_>>())
        .find(|r| r[0] == eta && r[1] == i as f64)
        .unwrap_or_else(|| panic!("no row eta = {eta}, i = {i}"))[3]
}

/// The cantilever of slenderness `sigma` (ADR 1119 D2): L = 1, section `b` by `2 b`, `b = sqrt(12)/sigma`, Hex20, clamped at x = 0, with
/// `0.8 sigma` elements along it: element length over `b` is 0.36 at every `sigma`.
fn beam(sigma: f64) -> SolidModel {
    let b = 12f64.sqrt() / sigma;
    let t = 2.0 * b;
    let base = hex_box([0.0, -b / 2.0, -t / 2.0], [1.0, b, t], [(0.8 * sigma) as usize, 2, 2]).unwrap();
    let mesh = upgrade_to_hex20(&base).unwrap().0;
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m
}

fn options() -> RotatingOptions {
    RotatingOptions::new(6).modal(
        ModalOptions::new(6)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-12),
    )
}

/// `phi^T M_c phi / phi^T M phi`: the share of the kinetic energy in component `c`.
fn share(model: &SolidModel, m: &CsrMatrix, phi: &[f64], c: usize) -> f64 {
    let dofs = model.dof_map();
    let (mut part, mut all) = (0.0, 0.0);
    for r in 0..m.n {
        let rc = dofs.node_component(r).unwrap().1;
        for p in m.row_ptr[r]..m.row_ptr[r + 1] {
            let v = m.val[p] * phi[r] * phi[m.col[p]];
            all += v;
            if rc == c {
                part += v;
            }
        }
    }
    part / all
}

fn modes_of(s: SpeedModes) -> ModalResult {
    match s {
        SpeedModes::Modes(r) => r,
        SpeedModes::LossOfStiffness(l) => panic!("unexpected loss of stiffness {l:?}"),
    }
}

/// `Lambda_1` and `Lambda_2` (ADR 1119 D2) of the solid of slenderness `sigma` at each `nu = 100 eta`.
fn lag_frequencies(sigma: f64) -> Vec<[f64; 2]> {
    let model = beam(sigma);
    let part = RotatingPart::new(&model, AXIS, ORIGIN, &options()).unwrap();
    let c = (E / RHO).sqrt();
    ETA.iter()
        .map(|&eta| {
            let nu = SIGMA_TABLE * eta;
            let r = modes_of(part.modes(nu * c / sigma).unwrap());
            let lag: Vec<f64> = (0..r.modes.len())
                .filter(|&i| share(&model, part.mass(), &r.modes[i], 1) > 0.5)
                .map(|i| r.eigenvalues[i].sqrt() * sigma / c)
                .collect();
            assert!(
                lag.len() >= 2,
                "sigma {sigma}, nu {nu}: fewer than two lag modes in {:?}",
                r.eigenvalues
            );
            println!(
                "sigma {sigma}, nu {nu}: Lambda_1 = {:.7}, Lambda_2 = {:.7}",
                lag[0], lag[1]
            );
            [lag[0], lag[1]]
        })
        .collect()
}

/// The Bernoulli-Euler values of ADR 1337 D3 for each speed: modes 1 and 2.
const RITZ: [[f64; 2]; 4] = [
    [3.51601527, 22.03449156],
    [3.62179696, 22.52631117],
    [4.07389586, 24.95001013],
    [5.04897488, 32.11968578],
];

/// Checks the rows of the registration whose id `keep` accepts (V1 to V8, P1 to P8, B1 to B8).
fn check_rows(keep: impl Fn(&str) -> bool) {
    let l: Vec<Vec<[f64; 2]>> = [200.0, 400.0, 800.0].iter().map(|&s| lag_frequencies(s)).collect();
    let mut missed = Vec::new();
    for mode in 0..2 {
        for (k, &eta) in ETA.iter().enumerate() {
            let limit = |i: usize| (4.0 * l[i + 1][k][mode] - l[i][k][mode]) / 3.0;
            let (coarse, fine) = (limit(0), limit(1));
            let reference = SIGMA_TABLE * table(eta, mode + 1);
            let id = 4 * mode + k + 1;
            println!(
                "mode {} eta {eta}: Lambda_inf(400,800) {fine:.7}, table {reference:.5}",
                mode + 1
            );
            for (name, value, max) in [
                ("V", (fine - reference).abs(), BAND),
                ("P", (fine - coarse).abs(), 0.1 * BAND),
                ("B", (fine - RITZ[k][mode]).abs(), 0.1 * BAND),
            ] {
                if !keep(&format!("{name}{id}")) {
                    continue;
                }
                let ok = value <= max;
                println!(
                    "  {name}{id}: {value:.3e} (limit <= {max:.0e}) {}",
                    if ok { "met" } else { "MISSED" }
                );
                if !ok {
                    missed.push(format!("{name}{id} = {value:e}"));
                }
            }
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}

#[test]
fn v1_to_v4_v6_to_v8_p1_to_p8_b1_to_b8_lag_frequencies_with_elements_of_one_shape() {
    check_rows(|id| id != "V5");
}

#[test]
#[ignore = "ADR 1337: V5 missed, 5.105e-4 against 5e-4; the exact beam value 22.0344916 is itself 5.084e-4 from the printed 0.22035"]
fn v5_mode_2_at_rest_against_table_1_known_miss() {
    check_rows(|id| id == "V5");
}
