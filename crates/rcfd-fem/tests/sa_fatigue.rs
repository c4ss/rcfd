//! F-413 (ADR 0449): high-cycle fatigue. Checks C1 to C6, H1 to H4, S1, F1 to F5, K1 to K3, Q1 to Q7, B1, B2, R1 to R8 of the
//! registration (X1 is in `sa_scaffold.rs`).

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::fatigue::{Equivalent, FatigueField, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions};
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, Load, Material, SolidModel};
use std::f64::consts::PI;

const SF: f64 = 900e6;
const BB: f64 = -0.09;
const SU: f64 = 600e6;
const E_MOD: f64 = 2e11;
const RHO: f64 = 7850.0;

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {} ({detail})", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(name.to_string());
        }
    }
    fn at_most(&mut self, name: &str, x: f64, limit: f64) {
        self.holds(name, x <= limit, &format!("{x:.3e} against {limit:.0e}"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn rel(x: f64, y: f64) -> f64 {
    (x / y - 1.0).abs()
}

fn basquin() -> SnCurve {
    SnCurve::basquin(SF, BB).unwrap()
}

// ------------------------------------------------------------------------------------------------- C1 to C6

// ------------------------------------------------------------------------------------------------- H1 to H4

// ------------------------------------------------------------------------------------------------- S1

// ------------------------------------------------------------------------------------------------- F1 to F5

const CL: f64 = 0.5;
const CB: f64 = 0.05;
const CH: f64 = 0.05;
const P_S: f64 = 100e6 * CB * CH * CH / (6.0 * CL);
const P_A: f64 = 150e6 * CB * CH * CH / (6.0 * CL);

fn cantilever(p: f64) -> SolidModel {
    let (mut mesh, _) = upgrade_to_hex20(&hex_box([0.0; 3], [CL, CB, CH], [20, 2, 4]).unwrap()).unwrap();
    let neutral: Vec<usize> = mesh
        .node_set("xmin")
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| (mesh.nodes()[n][2] - 0.5 * CH).abs() <= 1e-12)
        .collect();
    let y0: Vec<usize> = neutral
        .iter()
        .copied()
        .filter(|&n| mesh.nodes()[n][1].abs() <= 1e-12)
        .collect();
    assert_eq!(y0.len(), 1);
    mesh.add_node_set("root_neutral", neutral).unwrap();
    mesh.add_node_set("root_neutral_y", y0).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("root_neutral", 2, 0.0))
        .unwrap();
    m.add_constraint(Constraint::displacement("root_neutral_y", 1, 0.0))
        .unwrap();
    m.add_load(Load::traction("xmax", [0.0, 0.0, -p / (CB * CH)])).unwrap();
    m
}

fn nodal(model: &SolidModel, field: &IntegrationPointField, v: &[[f64; 6]]) -> Vec<[f64; 6]> {
    nodal_average(model, field, v, None)
        .unwrap()
        .into_iter()
        .map(|x| x.unwrap())
        .collect()
}

#[test]
fn f1_to_f5_cantilever() {
    let mut c = Checks::new();
    let t0 = std::time::Instant::now();
    let ms = cantilever(P_S);
    let mh = cantilever(P_A);
    let res = solve_static(&ms, &StaticOptions::default()).unwrap();
    let field = IntegrationPointField::from_result(&ms, &res).unwrap();
    let i = CB * CH.powi(3) / 12.0;
    let w1 = 1.875104f64.powi(2) * (E_MOD * i / (RHO * CB * CH * CL.powi(4))).sqrt();
    let w = 0.01 * w1;
    let dh = DirectHarmonic::new(&mh, &DirectHarmonicOptions::new()).unwrap();
    let resp = dh.response(&HarmonicLoad::from_model(&mh).unwrap(), w).unwrap();
    let st = dh.stress(&mh, &resp).unwrap();
    println!(
        "cantilever: {} unknowns, w = {w:.4} rad/s, {:.2} s",
        resp.re.len(),
        t0.elapsed().as_secs_f64()
    );
    let spec = FatigueSpec::new(
        basquin(),
        MeanStressCorrection::new(MeanStress::Goodman { ultimate: SU }),
        Equivalent::VonMises,
    );
    let f_hz = w / (2.0 * PI);
    let (nm, nr, ni) = (
        nodal(&ms, &field, field.stress()),
        nodal(&ms, &field, &st.re),
        nodal(&ms, &field, &st.im),
    );
    let fld = FatigueField::harmonic(&spec, Some(&nm), &nr, &ni, f_hz).unwrap();
    let p = fld.largest_damage().unwrap();
    let x = ms.mesh().nodes()[p];
    c.holds(
        "F1 largest damage on the root surface (x = 0, z = h)",
        x[0].abs() <= 1e-12 && (x[2] - CH).abs() <= 1e-12,
        &format!("node {p} at {x:?}"),
    );
    let sa = 6.0 * P_A * CL / (CB * CH * CH);
    let sm = 6.0 * P_S * CL / (CB * CH * CH);
    let n_hand = (sa / (1.0 - sm / SU) / SF).powf(1.0 / BB) / 2.0;
    let r = fld.points[p].life / n_hand;
    c.holds(
        "F2 life over the hand life in [0.767541, 1.308433]",
        (0.767541..=1.308433).contains(&r),
        &format!("{r:.6} (life {:.6e}, hand {n_hand:.6e})", fld.points[p].life),
    );
    c.at_most(
        "F3 amplitude against 6 P_a L/(b h^2)",
        rel(fld.points[p].amplitude, sa),
        0.02,
    );
    c.at_most("F3 mean against 6 P_s L/(b h^2)", rel(fld.points[p].mean, sm), 0.02);
    let ip = FatigueField::harmonic(&spec, Some(field.stress()), &st.re, &st.im, f_hz).unwrap();
    let q = ip.largest_damage().unwrap();
    let y: Vec3 = field.positions()[q];
    c.holds(
        "F4 integration point of largest damage x < L/20, z > 3h/4",
        y[0] < CL / 20.0 && y[2] > 0.75 * CH,
        &format!("point {q} at {y:?}"),
    );
    let pt = spec.evaluate_harmonic(&nm[p], &nr[p], &ni[p]).unwrap();
    c.holds("F5 field equals evaluate_harmonic", pt == fld.points[p], "bit-equal");
    c.at_most(
        "F5 damage rate = f/life",
        rel(fld.damage_rate(p), f_hz / fld.points[p].life),
        1e-15,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- K1 to K3

// ------------------------------------------------------------------------------------------------- Q1 to Q7

// ------------------------------------------------------------------------------------------------- B1, B2

// ------------------------------------------------------------------------------------------------- R1 to R8
