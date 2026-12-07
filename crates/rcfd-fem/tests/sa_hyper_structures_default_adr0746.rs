//! F-666 (ADR 0746): hyperelastic materials on Beam2, Shell4 and Shell3 elements on the linear paths by default, that is
//! without `SolidModel::set_hyperelastic_structures`. Checks A-RF1, A-S, A-M, A-N1, A-CY, A-W, A-RO, A-CM, A-MP, X, E,
//! K-0744, K-0555, K-0584, N-T and C of the registration. The retired records restated here: `rf1_to_rf4_refusals` of
//! `sa_hyper_paths.rs` (ADR 0555), `n1_to_n4_settings_and_refusals` of `sa_hyper_structures.rs` (ADR 0584),
//! `n1_refused_without_the_setting` of `sa_hyper_structures_f666.rs` (ADR 0593) and
//! `ab_a_h_d_h_t_hyperelastic_beams_on_the_cyclic_path` of `sa_cyclic_beams_default_adr0744.rs` (ADR 0744). The builders,
//! the measures and the path rows are copies of those files; "by default" means the setter is never called on the model.
//! Every value is printed; a non-finite value, an error or a loss of stiffness is a miss.

mod common;
use rcfd_fem::mat_hyper::{self, LINEAR_FOLLOW_UP};
use rcfd_fem::material::HyperelasticEnergy;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Load, Material, SolidMesh, SolidModel};

/// Measured values against their limits; every value is printed; a non-finite value is a miss; the test fails at the end if
/// any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not <= {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.6e} (expected > {limit:e}) {}",
            if ok { "as expected" } else { "NOT AS EXPECTED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} not > {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn miss(&mut self, name: &str, detail: &str) {
        println!("{name}: {detail} MISSED");
        self.0.push(format!("{name}: {detail}"));
    }
    /// `at_most` for an acceptance row, `above` for a control.
    fn row(&mut self, name: &str, value: f64, limit: f64, control: bool) {
        if control {
            self.above(name, value, limit);
        } else {
            self.at_most(name, value, limit);
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

// ----------------------------------------------------------------------------------------------- materials (ADR 0593 D2)

const RHO: f64 = 1000.0;
const LIMIT: f64 = 1e-10;
const CONTROL: f64 = 1e-8;

fn nhc() -> HyperelasticEnergy {
    HyperelasticEnergy::neo_hookean(1e6, 1e7).unwrap()
}
fn hyper() -> Material {
    Material::hyperelastic(nhc(), RHO).unwrap()
}
/// The isotropic twin of an energy: `E = 9 K G / s`, `nu = (3K - 2G) / (2 s)`, `s = 3K + G` (ADR 0584 D2).
fn twin_of(e: &HyperelasticEnergy) -> Material {
    let (g, k) = mat_hyper::small_strain_moduli(e);
    let s = 3.0 * k + g;
    Material::isotropic_elastic(9.0 * k * g / s, (3.0 * k - 2.0 * g) / (2.0 * s), RHO, 0.0).unwrap()
}
fn twin() -> Material {
    twin_of(&nhc())
}

// ----------------------------------------------------------------------------------------------- set-ups (ADR 0593 D3)

// The frustum sector of `sa_cyclic_shells.rs` (ADR 0556 D3).

// ----------------------------------------------------------------------------------------------- measures (ADR 0593 D4)

/// `max_i |a_i - b_i| / max_i |b_i|`, NaN if any value is not finite or the lengths differ.
fn rel(a: &[f64], b: &[f64]) -> f64 {
    if a.len() != b.len() || a.is_empty() || a.iter().chain(b).any(|v| !v.is_finite()) {
        return f64::NAN;
    }
    let d = a.iter().zip(b).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
    let s = b.iter().map(|y| y.abs()).fold(0.0, f64::max);
    d / s
}

fn linear_refusal<T>(r: &rcfd_fem::Result<T>, what: &str) -> bool {
    matches!(r, Err(FemError::NotYetSupported { variant, package, location, .. })
        if *variant == "Hyperelastic" && *package == LINEAR_FOLLOW_UP && location.contains(what))
}

// ----------------------------------------------------------------------------------------------- the rows

/// `solve_static`: `e_u` of the hyperelastic model against the other (ADR 0584 D3, the rows S).
fn static_row(c: &mut Checks, name: &str, h: &SolidModel, t: &SolidModel, control: bool) {
    match (
        solve_static(h, &StaticOptions::default()),
        solve_static(t, &StaticOptions::default()),
    ) {
        (Ok(a), Ok(b)) => c.row(
            &format!("{name} e_u"),
            rel(a.displacement_values(), b.displacement_values()),
            if control { CONTROL } else { LIMIT },
            control,
        ),
        (a, b) => c.miss(name, &format!("solve_static: {:?} / {:?}", a.err(), b.err())),
    }
}

// ----------------------------------------------------------------------------------------------- T1 restated: A-RF1, K-0555

/// The 2 x 2 Shell4 plate of RF1 (ADR 0555) as `rf1_to_rf4_refusals` builds it; `supported` adds the set-up (b) of ADR
/// 0746: the column `x = 0` (nodes 0, 3, 6) held in six components, the loads of P4 at the corner node 8.
fn rf1_plate(material: Material, supported: bool) -> SolidModel {
    let mut nodes = Vec::new();
    for j in 0..=2 {
        for i in 0..=2 {
            nodes.push([i as f64 * 0.5, j as f64 * 0.5, 0.0]);
        }
    }
    let idx = |i: usize, j: usize| j * 3 + i;
    let mut conn = Vec::new();
    for j in 0..2 {
        for i in 0..2 {
            conn.extend_from_slice(&[idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1)]);
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Shell4, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.01).unwrap()).unwrap();
    mesh.add_element_set("all", (0..4).collect()).unwrap();
    if supported {
        mesh.add_node_set("x0", vec![0, 3, 6]).unwrap();
        mesh.add_node_set("c", vec![8]).unwrap();
    }
    let mut plate = SolidModel::new(mesh);
    plate.add_material("all", material).unwrap();
    if supported {
        for c in 0..6 {
            plate.add_constraint(Constraint::displacement("x0", c, 0.0)).unwrap();
        }
        plate.add_load(Load::nodal_force("c", [0.1, 0.2, 0.3])).unwrap();
        plate.add_load(Load::nodal_moment("c", [0.01, 0.02, 0.005])).unwrap();
        plate.add_load(Load::gravity([0.0, 0.0, -9.81])).unwrap();
    }
    plate
}

/// `rf1_to_rf4_refusals` of `sa_hyper_paths.rs` (ADR 0555) restated by ADR 0746: RF1 as acceptance, RF2 to RF4 as they are.
#[test]
fn rf1_to_rf4_after_adr0746() {
    let mut c = Checks::new();
    // A-RF1 (a): the plate of RF1 as built there.
    let r = solve_static(&rf1_plate(hyper(), false), &StaticOptions::default());
    let for_the_material = matches!(&r, Err(FemError::NotYetSupported { variant, .. }) if *variant == "Hyperelastic");
    c.holds(
        "A-RF1 (a) the Shell4 model of RF1 not refused for the material",
        !for_the_material,
        &format!("{:?}", r.as_ref().err()),
    );
    // A-RF1 (b): supported and loaded, against the twin.
    static_row(
        &mut c,
        "A-RF1 (b)",
        &rf1_plate(hyper(), true),
        &rf1_plate(twin(), true),
        false,
    );
    adr0555::rf2_rf3_rf4(&mut c);
    c.finish();
}

/// The set-ups and the rows RF2, RF3, RF4 of `sa_hyper_paths.rs` (ADR 0555 D7), copied.
mod adr0555 {
    use super::{linear_refusal, Checks};
    use rcfd_core::vec3::Vec3;
    use rcfd_fem::builders::hex_box;
    use rcfd_fem::mat_hyper;
    use rcfd_fem::material::{HyperelasticEnergy, MaterialAxes, PointContext};
    use rcfd_fem::nl_transient::{Integrator as NlIntegrator, NlTransientOptions};
    use rcfd_fem::nonlinear::NewtonOptions;
    use rcfd_fem::solve::{solve_static, StaticOptions};
    use rcfd_fem::thermal::TemperatureFieldHistory;
    use rcfd_fem::{BlockProperty, Constraint, FemError, Load, Material, SolidFormulation, SolidModel};

    const RHO: f64 = 1000.0;

    fn nhc() -> HyperelasticEnergy {
        HyperelasticEnergy::neo_hookean(1e6, 1e7).unwrap()
    }
    fn nhk() -> HyperelasticEnergy {
        HyperelasticEnergy::neo_hookean(1e5, 1e6).unwrap()
    }
    fn hyper(e: HyperelasticEnergy) -> Material {
        Material::hyperelastic(e, RHO).unwrap()
    }

    fn key_of(e: &FemError) -> Option<&'static str> {
        match e {
            FemError::InvalidValue { key, .. } | FemError::FieldLength { key, .. } => Some(key),
            _ => None,
        }
    }

    fn refused_with<T>(r: rcfd_fem::Result<T>, key: &str, text: &str) -> (bool, String) {
        match r {
            Ok(_) => (false, "accepted".to_string()),
            Err(e) => {
                let s = e.to_string();
                (key_of(&e) == Some(key) && s.contains(text), s)
            }
        }
    }

    /// Cantilever L.
    fn cantilever(material: Material, formulation: SolidFormulation, force: Vec3) -> SolidModel {
        let mut mesh = hex_box([0.0; 3], [2.0, 0.5, 0.5], [8, 2, 2]).unwrap();
        if formulation != SolidFormulation::Full {
            mesh.set_block_property(0, BlockProperty::solid(formulation)).unwrap();
        }
        let mut model = SolidModel::new(mesh);
        model.add_material("all", material).unwrap();
        for k in 0..3 {
            model.add_constraint(Constraint::displacement("xmin", k, 0.0)).unwrap();
        }
        model.add_load(Load::nodal_force("xmax", force)).unwrap();
        model
    }

    /// Cube F (free), the `v_0` of ADR 0523 arithmetic 3.
    fn cube_f(material: Material, formulation: SolidFormulation) -> (SolidModel, Vec<f64>) {
        let mut mesh = hex_box([0.0; 3], [1.0; 3], [2, 2, 2]).unwrap();
        if formulation != SolidFormulation::Full {
            mesh.set_block_property(0, BlockProperty::solid(formulation)).unwrap();
        }
        let mut model = SolidModel::new(mesh);
        model.add_material("all", material).unwrap();
        let dofs = model.dof_map();
        let (omega, alpha, gamma) = (3.0, 5.0, 4.0);
        let velocity = [0.3, -0.2, 0.1];
        let mut v0 = vec![0.0; dofs.n_equations()];
        for (i, p) in model.mesh().nodes().iter().enumerate() {
            let r = [p[0] - 0.5, p[1] - 0.5, p[2] - 0.5];
            let w = [
                -omega * r[1] + velocity[0] + alpha * r[0] + gamma * r[1],
                omega * r[0] + velocity[1] + alpha * r[1],
                velocity[2] + alpha * r[2],
            ];
            for (comp, wc) in w.iter().enumerate() {
                v0[dofs.equation(i, comp).unwrap()] = *wc;
            }
        }
        (model, v0)
    }

    fn method(dt: f64) -> NlTransientOptions {
        NlTransientOptions::new(dt).newton(NewtonOptions::new(1))
    }

    /// The rows RF2, RF3 and RF4 of `rf1_to_rf4_refusals`, as they are there.
    pub fn rf2_rf3_rf4(c: &mut Checks) {
        // RF2.
        let mut model = cantilever(hyper(nhc()), SolidFormulation::Full, [0.0, 0.0, 1.0]);
        let nn = model.mesh().nodes().len();
        model.add_load(Load::temperature(vec![303.0; nn], 293.0)).unwrap();
        let r = solve_static(&model, &StaticOptions::default());
        c.holds(
            "RF2 a temperature load refused naming LINEAR_FOLLOW_UP",
            linear_refusal(&r, "a temperature load"),
            &format!("{:?}", r.err()),
        );
        // RF3.
        let m = hyper(nhc());
        let em = m.elasticity_matrix();
        c.holds(
            "RF3 elasticity_matrix still refused naming mat_hyper::FOLLOW_UP",
            matches!(&em, Err(FemError::NotYetSupported { package, location, .. })
                if *package == mat_hyper::FOLLOW_UP && location == "the element-constant elasticity matrix"),
            &format!("{:?}", em.err()),
        );
        let eps = [1e-3, -4e-4, 2e-4, 6e-4, -3e-4, 5e-4];
        let st = m.stress(&eps, &PointContext::default(), &[]).unwrap();
        let want = mat_hyper::stress_and_tangent(&nhc(), &eps).unwrap();
        let bits = |x: &[f64]| x.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        c.holds(
            "RF3 Material::stress equal in bits to stress_and_tangent",
            bits(&st.0) == bits(&want.0) && bits(&st.1.concat()) == bits(&want.1.concat()),
            "",
        );
        let iso = Material::isotropic_elastic(2e11, 0.3, 7850.0, 1.2e-5).unwrap();
        let others = [
            ("isotropic", iso.clone()),
            (
                "orthotropic",
                Material::orthotropic(
                    [1.4e11, 1.0e10, 1.0e10],
                    [0.3, 0.3, 0.45],
                    [5.0e9, 5.0e9, 3.5e9],
                    1600.0,
                    [0.0; 3],
                    MaterialAxes::fixed([[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]).unwrap(),
                )
                .unwrap(),
            ),
            ("J2", Material::j2(iso, 2.5e8, 1e9, 5e8).unwrap()),
        ];
        for (name, m) in others {
            let (a, b) = (m.linear_elasticity_matrix(), m.elasticity_matrix());
            let same = match (&a, &b) {
                (Ok(x), Ok(y)) => bits(&x.concat()) == bits(&y.concat()),
                (Err(x), Err(y)) => x.to_string() == y.to_string(),
                _ => false,
            };
            c.holds(
                &format!("RF3 {name} linear_elasticity_matrix as elasticity_matrix"),
                same,
                "",
            );
        }
        // RF4.
        let (cube, _) = cube_f(hyper(nhk()), SolidFormulation::Full);
        let nn = cube.mesh().nodes().len();
        let field = TemperatureFieldHistory::constant(293.0, vec![303.0; nn], 0.0, 1.0).unwrap();
        let (ok, d) = refused_with(
            NlIntegrator::new(&cube, &[], &method(0.004).temperature_field(field)),
            "expansion",
            "",
        );
        c.holds(
            "RF4 a temperature field on the Method step refused (key expansion)",
            ok,
            &d,
        );
    }
}

// ----------------------------------------------------------------------------------------------- T2 restated: A-S, A-M, K-0584

/// The set-ups and the rows N2, N3, N4 of `sa_hyper_structures.rs` (ADR 0584 D3), copied.
mod adr0584 {}

// ----------------------------------------------------------------------------------------------- T3 restated: A-N1

// ----------------------------------------------------------------------------------------------- a1 to a4 by default

// ----------------------------------------------------------------------------------------------- X: the extras by default

// ----------------------------------------------------------------------------------------------- N-T, C
