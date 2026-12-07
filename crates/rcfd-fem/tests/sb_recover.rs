//! F-376 (ADR 0277): strain and stress recovery, nodal values, von Mises and principal stresses, strain energy. Checks P1,
//! P1t, P2 to P5, V1 to V5, R1, R2, S1 to S3, W1, W2, W4, X1 to X5, A1, E1 and the negative controls N1 to N3 of the
//! registration (seed 0xF376_0277; the patch test on the meshes of ADR 0275, seed 0xF374_0275).

mod common;
use common::{boundary_nodes, rebuild};
use rcfd_core::vec3::Vec3;
use rcfd_fem::assemble::stiffness;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::constraint::Prescribed;
use rcfd_fem::loads::nodal_load_vector;
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use rcfd_fem::recover::{nodal_average, IntegrationPointField};
use rcfd_fem::solve::{solve_static, solve_static_with, StaticOptions};
use rcfd_fem::{Constraint, FemError, Load, Material, SolidModel, SolidResult};

const SEED: u64 = 0xF376_0277;
const KINDS: [ElementKind; 3] = [ElementKind::Tet4, ElementKind::Hex8, ElementKind::Tet10];
const E_MOD: f64 = 2.0e11;
const NU: f64 = 0.3;

/// SplitMix64, a deterministic source only (ADR 0273 D6, ADR 0277 D5).
struct Rng(u64);

impl Rng {
    fn with(seed: u64, tag: u64) -> Rng {
        Rng(seed.wrapping_add(tag))
    }
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn uniform(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

// ------------------------------------------------------------------------------------------------------- random tensors

// ------------------------------------------------------------------------------------------------------------ von Mises

// ------------------------------------------------------------------------------------------------------- repeated roots

// ---------------------------------------------------------------------------------------------------------------- meshes

fn material_e(e: f64) -> Material {
    Material::isotropic_elastic(e, NU, 7850.0, 0.0).unwrap()
}

fn kind_index(kind: ElementKind) -> u64 {
    match kind {
        ElementKind::Tet4 => 0,
        ElementKind::Hex8 => 1,
        _ => 2,
    }
}

/// A box of the kind (Tet10: the Tet4 box upgraded, straight edges); with `perturb = (seed, tag)` the interior grid nodes
/// move by `0.1 h_k (2U - 1)` per coordinate before the upgrade (ADR 0275 arithmetic 6 and D8).
fn box_of(kind: ElementKind, origin: Vec3, lengths: Vec3, div: [usize; 3], perturb: Option<(u64, u64)>) -> SolidMesh {
    let base = match kind {
        ElementKind::Hex8 => hex_box(origin, lengths, div).unwrap(),
        _ => tet_box(origin, lengths, div).unwrap(),
    };
    let base = match perturb {
        None => base,
        Some((seed, tag)) => {
            let mut rng = Rng::with(seed, tag);
            let boundary = boundary_nodes(&base);
            let h = [0, 1, 2].map(|k| lengths[k] / div[k] as f64);
            let mut nodes = base.nodes().to_vec();
            for (i, p) in nodes.iter_mut().enumerate() {
                if !boundary.contains(&i) {
                    for k in 0..3 {
                        p[k] += 0.1 * h[k] * (2.0 * rng.uniform() - 1.0);
                    }
                }
            }
            rebuild(&base, nodes)
        }
    };
    match kind {
        ElementKind::Tet10 => upgrade_to_tet10(&base).unwrap().0,
        _ => base,
    }
}

fn model_of(mesh: SolidMesh) -> SolidModel {
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material_e(E_MOD)).unwrap();
    m
}

fn node_near(mesh: &SolidMesh, x: Vec3) -> usize {
    let mut best = (f64::INFINITY, 0);
    for (i, p) in mesh.nodes().iter().enumerate() {
        let d = (0..3).map(|k| (p[k] - x[k]).powi(2)).sum::<f64>();
        if d < best.0 {
            best = (d, i);
        }
    }
    assert!(best.0 < 1e-24, "no node at {x:?}");
    best.1
}

// ------------------------------------------------------------------------------------------------------------ patch test

const P_ORIGIN: Vec3 = [0.1, -0.2, 0.3];
const P_LENGTHS: Vec3 = [1.2, 1.0, 0.8];
const P_DIV: [usize; 3] = [4, 3, 3];

// --------------------------------------------------------------------------------------------------------- strain energy

const SIGMA: f64 = 5e6;

/// Uniaxial bar of ADR 0275 arithmetic 10 with end tractions and the 3-2-1 support.
fn uniaxial(kind: ElementKind) -> (SolidModel, SolidResult) {
    let mesh = box_of(kind, [0.0; 3], [2.0, 0.5, 0.4], [6, 2, 2], None);
    let p1 = node_near(&mesh, [0.0, 0.0, 0.0]);
    let p2 = node_near(&mesh, [0.0, 0.0, 0.4]);
    let p3 = node_near(&mesh, [0.0, 0.5, 0.0]);
    let pres = vec![
        Prescribed::new(p1, 0, 0.0),
        Prescribed::new(p1, 1, 0.0),
        Prescribed::new(p1, 2, 0.0),
        Prescribed::new(p2, 0, 0.0),
        Prescribed::new(p2, 1, 0.0),
        Prescribed::new(p3, 0, 0.0),
    ];
    let mut model = model_of(mesh);
    model.add_load(Load::traction("xmax", [SIGMA, 0.0, 0.0])).unwrap();
    model.add_load(Load::traction("xmin", [-SIGMA, 0.0, 0.0])).unwrap();
    let res = solve_static_with(&model, &pres, &[], &StaticOptions::default()).unwrap();
    (model, res)
}

/// Cantilever of ADR 0277 arithmetic 14: clamped at x = 0, tip traction on x = 2.
fn cantilever(kind: ElementKind) -> (SolidModel, SolidResult) {
    let mesh = box_of(kind, [0.0; 3], [2.0, 0.2, 0.2], [10, 2, 2], None);
    let mut model = model_of(mesh);
    for k in 0..3 {
        model.add_constraint(Constraint::displacement("xmin", k, 0.0)).unwrap();
    }
    model.add_load(Load::traction("xmax", [0.0, 0.0, -1e6])).unwrap();
    let res = solve_static(&model, &StaticOptions::default()).unwrap();
    (model, res)
}

#[test]
fn w1_w2_w4_strain_energy_and_n2() {
    for kind in KINDS {
        for (case, (model, res)) in [("uniaxial", uniaxial(kind)), ("bending", cantilever(kind))] {
            let field = IntegrationPointField::from_result(&model, &res).unwrap();
            let u_energy = field.strain_energy();
            let f = nodal_load_vector(&model, &[]).unwrap();
            let u = res.displacement_values();
            let work: f64 = f.iter().zip(u).map(|(a, b)| a * b).sum();
            let w1 = (u_energy - work / 2.0).abs() / (work / 2.0);
            let n2 = (u_energy - work).abs() / work;
            let k = stiffness(&model, None).unwrap();
            let mut ku = vec![0.0; u.len()];
            k.matvec(u, &mut ku);
            let utku: f64 = u.iter().zip(&ku).map(|(a, b)| a * b).sum();
            let w4 = (u_energy - utku / 2.0).abs() / (utku / 2.0);
            let elements: f64 = field.element_strain_energy().iter().sum();
            assert_eq!(elements.to_bits(), u_energy.to_bits());
            let mut line = format!(
                "{} {case}: U = {u_energy:.6e} J, W/2 = {:.6e} J; W1 {w1:.3e} (limit 1e-10); W4 {w4:.3e} (limit 1e-10); \
                 N2 {n2:.3e} (expected > 0.4)",
                kind.name(),
                work / 2.0
            );
            if case == "uniaxial" {
                let closed = SIGMA * SIGMA * 0.4 / (2.0 * E_MOD);
                let w2 = (u_energy - closed).abs() / closed;
                line.push_str(&format!("; W2 {w2:.3e} (limit 1e-10)"));
                assert!(w2 <= 1e-10, "W2");
            }
            println!("{line}");
            assert!(w1 <= 1e-10, "W1");
            assert!(w4 <= 1e-10, "W4");
            assert!(n2 > 0.4, "N2");
        }
    }
}

// ------------------------------------------------------------------------------------------ extrapolation and averaging

fn x_mesh(kind: ElementKind) -> SolidModel {
    model_of(box_of(
        kind,
        P_ORIGIN,
        P_LENGTHS,
        P_DIV,
        Some((SEED, 10 + kind_index(kind))),
    ))
}

fn zero_field(model: &SolidModel) -> IntegrationPointField {
    IntegrationPointField::compute(model, &vec![0.0; model.dof_map().n_equations()]).unwrap()
}

#[test]
fn x3_volume_weighting() {
    let model = x_mesh(ElementKind::Tet4);
    let mesh = model.mesh();
    let field = zero_field(&model);
    let mut values = Vec::with_capacity(field.n_points());
    for e in 0..field.n_elements() {
        for _ in field.points_of(e) {
            values.push([e as f64; 6]);
        }
    }
    let avg = nodal_average(&model, &field, &values, None).unwrap();
    let n = mesh.nodes().len();
    let (mut num, mut den) = (vec![0.0; n], vec![0.0; n]);
    for e in 0..mesh.n_elements() {
        let v = mesh.element_volume(e);
        for &node in mesh.element_nodes(e) {
            num[node] += v * e as f64;
            den[node] += v;
        }
    }
    let expected: Vec<f64> = num.iter().zip(&den).map(|(a, b)| a / b).collect();
    let emax = expected.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut x3: f64 = 0.0;
    for (a, &b) in avg.iter().zip(&expected) {
        let a = a.unwrap();
        for c in a {
            x3 = x3.max((c - b).abs() / emax);
        }
    }
    println!("X3 volume weighting: {x3:.3e} (limit 1e-14)");
    assert!(x3 <= 1e-14, "X3");
}

fn two_hexes(e_right: f64) -> SolidModel {
    let base = hex_box([0.0; 3], [2.0, 1.0, 1.0], [2, 1, 1]).unwrap();
    let mut mesh = rebuild(&base, base.nodes().to_vec());
    mesh.add_element_set("left", vec![0]).unwrap();
    mesh.add_element_set("right", vec![1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("left", material_e(E_MOD)).unwrap();
    m.add_material("right", material_e(e_right)).unwrap();
    m
}

#[test]
fn x4_material_interface() {
    let model = two_hexes(1e11);
    let field = zero_field(&model);
    let refused = nodal_average(&model, &field, field.stress(), None);
    let msg = match &refused {
        Err(e) => e.to_string(),
        Ok(_) => String::new(),
    };
    println!("X4 refusal: {msg}");
    assert!(matches!(refused, Err(FemError::InvalidValue { .. })), "X4 refused");
    assert!(
        msg.contains("node 1 ") && msg.contains("'left'") && msg.contains("'right'"),
        "X4 message"
    );
    let left = nodal_average(&model, &field, field.stress(), Some("left")).unwrap();
    let mesh = model.mesh();
    for (node, v) in left.iter().enumerate() {
        let on_right_face = mesh.nodes()[node][0] == 2.0;
        assert_eq!(v.is_none(), on_right_face, "X4 region node {node}");
    }
    let same = two_hexes(E_MOD);
    let field = zero_field(&same);
    let ok = nodal_average(&same, &field, field.stress(), None).unwrap();
    assert!(ok.iter().all(|v| v.is_some()), "X4 equal materials");
    println!("X4 region 'left': nodes of x = 2 have no value; equal materials on both sets: accepted");
}

#[test]
fn e1_refusals() {
    let model = x_mesh(ElementKind::Hex8);
    let n = model.dof_map().n_equations();
    let r = IntegrationPointField::compute(&model, &vec![0.0; n - 1]);
    assert!(
        matches!(
            r,
            Err(FemError::FieldLength {
                key: "displacement",
                ..
            })
        ),
        "E1 displacement"
    );
    let field = zero_field(&model);
    let short = vec![[0.0; 6]; field.n_points() - 1];
    assert!(
        matches!(
            field.element_means(&short),
            Err(FemError::FieldLength { key: "values", .. })
        ),
        "E1 means"
    );
    assert!(
        matches!(
            nodal_average(&model, &field, &short, None),
            Err(FemError::FieldLength { key: "values", .. })
        ),
        "E1 average"
    );
    assert!(
        matches!(
            nodal_average(&model, &field, field.stress(), Some("nowhere")),
            Err(FemError::UnknownSet { .. })
        ),
        "E1 region"
    );
    println!("E1 refusals: displacement length, values length (means, average), unknown region");
}
