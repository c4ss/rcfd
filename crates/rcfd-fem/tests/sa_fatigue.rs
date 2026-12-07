//! F-413 (ADR 0449): high-cycle fatigue. Checks C1 to C6, H1 to H4, S1, F1 to F5, K1 to K3, Q1 to Q7, B1, B2, R1 to R8 of the
//! registration (X1 is in `sa_scaffold.rs`).

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::fatigue::{
    safety_factor, Equivalent, FatigueField, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve,
};
use rcfd_fem::harmonic::HarmonicLoad;
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions};
use rcfd_fem::hex20::{faces, upgrade_to_hex20, upgrade_to_hex20_mapped};
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use std::f64::consts::PI;

const SF: f64 = 900e6;
const BB: f64 = -0.09;
const SU: f64 = 600e6;
const SY: f64 = 400e6;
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

fn hand_life(s: f64, b: f64) -> f64 {
    (s / SF).powf(1.0 / b) / 2.0
}

// ------------------------------------------------------------------------------------------------- C1 to C6

// ------------------------------------------------------------------------------------------------- H1 to H4

// ------------------------------------------------------------------------------------------------- S1

#[test]
fn s1_safety_factor() {
    let mut c = Checks::new();
    let curve = basquin();
    let nd: f64 = 1e7;
    let strength = SF * (2.0 * nd).powf(BB);
    let kinds = [
        ("None", MeanStressCorrection::new(MeanStress::None)),
        (
            "Goodman",
            MeanStressCorrection::new(MeanStress::Goodman { ultimate: SU }),
        ),
        ("Gerber", MeanStressCorrection::new(MeanStress::Gerber { ultimate: SU })),
        (
            "Soderberg",
            MeanStressCorrection::new(MeanStress::Soderberg { yield_strength: SY }),
        ),
    ];
    let mut w = 0.0f64;
    for (_, k) in &kinds {
        for (sa, sm) in [(150e6, 100e6), (150e6, -100e6)] {
            let l = safety_factor(&curve, k, sa, sm, nd).unwrap();
            let life = curve.life(k.equivalent_amplitude(l * sa, l * sm).unwrap()).unwrap();
            w = w.max(rel(life, nd));
        }
    }
    c.at_most("S1 life at lambda times the stress = design life", w, 1e-10);
    let lg = safety_factor(&curve, &kinds[1].1, 150e6, 100e6, nd).unwrap();
    c.at_most(
        "S1 Goodman lambda closed form",
        rel(lg, strength / (150e6 + strength * 100e6 / SU)),
        1e-12,
    );
    c.finish();
}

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

const HR: f64 = 0.005;
const HA: f64 = 0.1;
const HB: f64 = 0.05;
const HT: f64 = 0.001;
const S0: f64 = 50e6;

fn plate_map(p: Vec3) -> Vec3 {
    let (s, q) = (p[0], p[1]);
    let (circle, outer) = if q == 1.0 {
        ([0.0, HR], [0.0, HB])
    } else {
        let th = 0.5 * PI * q;
        let ell = q * (HA + HB);
        let o = if ell <= HB { [HA, ell] } else { [HA - (ell - HB), HB] };
        ([HR * th.cos(), HR * th.sin()], o)
    };
    let g = ((4.0 * s).exp() - 1.0) / (4f64.exp() - 1.0);
    [
        circle[0] + g * (outer[0] - circle[0]),
        circle[1] + g * (outer[1] - circle[1]),
        p[2],
    ]
}

fn plate() -> SolidModel {
    let (mut mesh, _) =
        upgrade_to_hex20_mapped(&hex_box([0.0; 3], [1.0, 1.0, HT], [24, 24, 1]).unwrap(), plate_map).unwrap();
    let right: Vec<_> = mesh
        .surface_set("xmax")
        .unwrap()
        .iter()
        .copied()
        .filter(|f| {
            let nodes = mesh.element_nodes(f.element);
            faces()[f.face]
                .iter()
                .all(|&a| (mesh.nodes()[nodes[a]][0] - HA).abs() <= 1e-12)
        })
        .collect();
    assert_eq!(right.len(), 8, "faces on x = A");
    mesh.add_surface_set("right", right).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(E_MOD, 0.0, RHO, 0.0).unwrap())
        .unwrap();
    m.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ymax", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    m.add_load(Load::traction("right", [S0, 0.0, 0.0])).unwrap();
    m
}

#[test]
fn k1_to_k3_plate_with_a_hole() {
    let mut c = Checks::new();
    let t0 = std::time::Instant::now();
    let model = plate();
    let mesh: &SolidMesh = model.mesh();
    let dh = DirectHarmonic::new(&model, &DirectHarmonicOptions::new()).unwrap();
    let resp = dh.response(&HarmonicLoad::from_model(&model).unwrap(), 100.0).unwrap();
    let st = dh.stress(&model, &resp).unwrap();
    println!(
        "plate: {} elements, {} nodes, {} unknowns, {:.2} s",
        mesh.n_elements(),
        mesh.nodes().len(),
        resp.re.len(),
        t0.elapsed().as_secs_f64()
    );
    let field = IntegrationPointField::compute(&model, &resp.re).unwrap();
    let (nr, ni) = (nodal(&model, &field, &st.re), nodal(&model, &field, &st.im));
    let edge: Vec<usize> = (0..mesh.nodes().len())
        .filter(|&n| {
            let x = mesh.nodes()[n];
            x[0].abs() <= 1e-9 && (x[1] - HR).abs() <= 1e-9
        })
        .collect();
    let sxx = edge.iter().map(|&n| nr[n][0].hypot(ni[n][0])).fold(0.0, f64::max);
    println!("hole edge nodes {edge:?}");
    c.at_most(
        "K1 s_xx amplitude at (0, r) against 3 sigma_0",
        rel(sxx, 3.0 * S0),
        0.03,
    );
    let spec = FatigueSpec::new(
        basquin(),
        MeanStressCorrection::new(MeanStress::None),
        Equivalent::VonMises,
    );
    let fld = FatigueField::harmonic(&spec, None, &nr, &ni, 100.0 / (2.0 * PI)).unwrap();
    let p = fld.largest_damage().unwrap();
    let x = mesh.nodes()[p];
    c.holds(
        "K2 largest damage at (0, r)",
        x[0].abs() <= 1e-9 && (x[1] - HR).abs() <= 1e-9,
        &format!("node {p} at {x:?}"),
    );
    let pt = fld.points[p];
    c.at_most(
        "K3 life = Basquin life of the von Mises amplitude",
        rel(pt.life, basquin().life(pt.amplitude).unwrap()),
        1e-12,
    );
    c.at_most(
        "K3 von Mises amplitude against 3 sigma_0",
        rel(pt.amplitude, 3.0 * S0),
        0.03,
    );
    let r = pt.life / hand_life(3.0 * S0, BB);
    c.holds(
        "K3 life over N(3 sigma_0) in [0.720053, 1.402751]",
        (0.720053..=1.402751).contains(&r),
        &format!("{r:.6}"),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- Q1 to Q7

// ------------------------------------------------------------------------------------------------- B1, B2

// ------------------------------------------------------------------------------------------------- R1 to R8
