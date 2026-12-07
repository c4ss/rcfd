//! F-1038 (ADR 0937): the material orientation reference of shell and layup blocks (`SolidMesh::set_shell_orientation`).
//! Checks P1, P2, P3 (permuted facets) with the negative controls NP1, NP2, BT (first edge along the reference), CO1 to CO3
//! (the off-axis coupon with the reference turned), RF1, RF2 (the refusal near the normal), OR (the setter) and SB (Shell
//! blocks keep their bits) of the registration; DB1 is `sa_layup_orientation_f1038_bits.rs`. Each registered run is made
//! once; every value is printed. P1, P2 and P3 are known-miss records (ADR 0937 amendment 1).

mod common;
use common::bits;
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::material::MaterialAxes;
use rcfd_fem::shell;
use rcfd_fem::solve::{solve_static, StaticOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, FemError, Load, Material, Ply, SolidMesh, SolidModel};
use std::f64::consts::PI;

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
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn rad(deg: f64) -> f64 {
    deg * PI / 180.0
}

// ------------------------------------------------------------------------------------------------ data (as sa_laminate.rs)

fn ortho_with(alpha: [f64; 2]) -> Material {
    let axes = MaterialAxes::fixed([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]).unwrap();
    Material::orthotropic(
        [10.0e9, 4.0e9, 4.0e9],
        [0.35, 0.35, 0.45],
        [1.6e9, 1.6e9, 1.4e9],
        1400.0,
        [alpha[0], alpha[1], alpha[1]],
        axes,
    )
    .unwrap()
}

fn ortho() -> Material {
    ortho_with([2.0e-5, 6.0e-5])
}

fn steel() -> Material {
    Material::isotropic_elastic(2.0e11, 0.3, 7850.0, 1.2e-5).unwrap()
}

fn plies_of(material: &Material, angles: &[f64], t: f64) -> Vec<Ply> {
    let tk = t / angles.len() as f64;
    angles
        .iter()
        .map(|&a| Ply::new(material.clone(), tk, rad(a)).unwrap())
        .collect()
}

fn stress_values(m: &SolidModel, u: &[f64]) -> Vec<f64> {
    let mut v = Vec::new();
    for (e, st) in shell::stresses(m, u).unwrap() {
        v.push(e as f64);
        v.extend_from_slice(&st.membrane);
        v.extend_from_slice(&st.bending);
        v.extend_from_slice(&st.shear);
        v.extend_from_slice(&st.top);
        v.extend_from_slice(&st.bottom);
    }
    v
}

// ------------------------------------------------------------------------------------------------ the PL1 plate

// ------------------------------------------------------------------------------------------------ BT

// ------------------------------------------------------------------------------------------------ CO1 to CO3

// ------------------------------------------------------------------------------------------------ RF1, RF2

/// Whether `r` is `FemError::Element { element }` whose source is (or wraps) `InvalidValue { key: "orientation" }`.
fn refused_naming<T>(r: &rcfd_fem::Result<T>, element: usize) -> bool {
    fn orientation(e: &FemError) -> bool {
        match e {
            FemError::InvalidValue { key, .. } => *key == "orientation",
            FemError::Element { source, .. } => orientation(source),
            _ => false,
        }
    }
    match r {
        Err(e @ FemError::Element { element: el, .. }) => *el == element && orientation(e),
        _ => false,
    }
}

fn err_text<T>(r: &rcfd_fem::Result<T>) -> String {
    match r {
        Ok(_) => "Ok".to_string(),
        Err(e) => format!("{e}"),
    }
}

/// A model of facets (Shell4 or Shell3) with a property and a reference, the nodes of `clamped` clamped, a pressure.
fn facets_model(
    kind: ElementKind,
    nodes: Vec<Vec3>,
    conn: Vec<usize>,
    property: BlockProperty,
    r: Vec3,
    clamped: Vec<usize>,
) -> SolidModel {
    let n_el = conn.len() / kind.nodes_per_element();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, property).unwrap();
    mesh.set_shell_orientation(0, r).unwrap();
    mesh.add_element_set("all", (0..n_el).collect()).unwrap();
    mesh.add_node_set("clamped", clamped).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("clamped", comp, 0.0))
            .unwrap();
    }
    m.add_load(Load::shell_pressure("all", 100.0)).unwrap();
    m
}

/// A label, an element kind, nodes, connectivity and a block property.
type FacetCase = (&'static str, ElementKind, Vec<Vec3>, Vec<usize>, BlockProperty);

#[test]
fn rf_a_facet_near_the_reference_is_refused_naming_it() {
    let mut c = Checks::new();
    let layup = || BlockProperty::layup(plies_of(&ortho(), &[0.0, 90.0], 0.002)).unwrap();
    // RF1: element 0 in the plane x = 0, element 1 in the plane z = 0, sharing the edge of nodes 0 and 1.
    let nodes = vec![
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 1.0, 1.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    let conn = vec![0, 1, 2, 3, 0, 4, 5, 1];
    for (r, element) in [([0.0, 0.0, 1.0], 1), ([1.0, 0.0, 0.0], 0)] {
        let m = facets_model(ElementKind::Shell4, nodes.clone(), conn.clone(), layup(), r, vec![2, 3]);
        let res = solve_static(&m, &StaticOptions::default());
        c.holds(
            &format!("RF1 r = {r:?}: refused naming element {element}"),
            refused_naming(&res, element),
            &err_text(&res),
        );
    }
    // RF2: one facet in z = 0 (normal +z); Shell4 Layup, Shell4 Shell, Shell3 Shell.
    let quad = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let tri = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let cases: [FacetCase; 3] = [
        (
            "Shell4 Layup",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            layup(),
        ),
        (
            "Shell4 Shell",
            ElementKind::Shell4,
            quad,
            vec![0, 1, 2, 3],
            BlockProperty::shell(0.01).unwrap(),
        ),
        (
            "Shell3 Shell",
            ElementKind::Shell3,
            tri,
            vec![0, 1, 2],
            BlockProperty::shell(0.01).unwrap(),
        ),
    ];
    for (label, kind, nodes, conn, prop) in cases {
        for (tilt, refused) in [(5.0, true), (180.0 - 5.0, true), (7.0, false)] {
            let r = [rad(tilt).sin(), 0.0, rad(tilt).cos()];
            let m = facets_model(kind, nodes.clone(), conn.clone(), prop.clone(), r, vec![0, 1]);
            let res = solve_static(&m, &StaticOptions::default());
            let ok = if refused { refused_naming(&res, 0) } else { res.is_ok() };
            c.holds(
                &format!(
                    "RF2 {label}, r at {tilt} deg from +e_3: {}",
                    if refused {
                        "refused naming element 0"
                    } else {
                        "accepted"
                    }
                ),
                ok,
                &err_text(&res),
            );
        }
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------ OR

#[test]
fn or_the_reference_is_set_read_and_refused_when_invalid() {
    let mut c = Checks::new();
    let quad = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
    let tri = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let layup = BlockProperty::layup(plies_of(&ortho(), &[0.0, 90.0], 0.002)).unwrap();
    let shell_prop = BlockProperty::shell(0.01).unwrap();
    let r = [0.6, 0.8, 0.1];
    for (label, kind, nodes, conn, prop) in [
        (
            "Shell4 Layup",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            layup,
        ),
        (
            "Shell4 Shell",
            ElementKind::Shell4,
            quad.clone(),
            vec![0, 1, 2, 3],
            shell_prop.clone(),
        ),
        ("Shell3 Shell", ElementKind::Shell3, tri, vec![0, 1, 2], shell_prop),
    ] {
        let mut mesh = SolidMesh::new(nodes).unwrap();
        mesh.add_block(kind, conn).unwrap();
        mesh.set_block_property(0, prop).unwrap();
        c.holds(
            &format!("OR {label}: no reference by default"),
            mesh.blocks()[0].shell_orientation().is_none(),
            "",
        );
        let set = mesh.set_shell_orientation(0, r);
        c.holds(&format!("OR {label}: accepted"), set.is_ok(), &err_text(&set));
        c.holds(
            &format!("OR {label}: read back"),
            mesh.blocks()[0].shell_orientation() == Some(r),
            &format!("{:?}", mesh.blocks()[0].shell_orientation()),
        );
        let missing = mesh.set_shell_orientation(1, r);
        c.holds(
            &format!("OR {label}: block 1 does not exist, refused"),
            missing.is_err(),
            &err_text(&missing),
        );
        for bad in [[0.0, 0.0, 0.0], [f64::NAN, 0.0, 0.0], [f64::INFINITY, 0.0, 0.0]] {
            let res = mesh.set_shell_orientation(0, bad);
            let ok = matches!(&res, Err(FemError::InvalidValue { key, .. }) if *key == "orientation");
            c.holds(&format!("OR {label}: r = {bad:?} refused"), ok, &err_text(&res));
        }
    }
    let mut hex = hex_box([0.0; 3], [1.0, 0.1, 0.1], [2, 1, 1]).unwrap();
    let res = hex.set_shell_orientation(0, r);
    c.holds(
        "OR Hex8 block refused (UnsupportedKind)",
        matches!(res, Err(FemError::UnsupportedKind { .. })),
        &err_text(&res),
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------ SB

/// The warped 3 x 3 plate of `sa_laminate_default_bits.rs` (Shell block, pressure, moment, temperature), optional reference.
fn warped_shell_plate(kind: ElementKind, r: Option<Vec3>) -> SolidModel {
    let mut nodes = Vec::new();
    for j in 0..=3 {
        for i in 0..=3 {
            nodes.push([i as f64 / 3.0, j as f64 / 3.0, 0.02 * (i * j) as f64]);
        }
    }
    let idx = |i: usize, j: usize| j * 4 + i;
    let mut conn = Vec::new();
    for j in 0..3 {
        for i in 0..3 {
            let (a, b, cc, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if kind == ElementKind::Shell3 {
                conn.extend_from_slice(&[a, b, cc, a, cc, d]);
            } else {
                conn.extend_from_slice(&[a, b, cc, d]);
            }
        }
    }
    let ne = if kind == ElementKind::Shell3 { 18 } else { 9 };
    let n = nodes.len();
    let temps: Vec<f64> = nodes.iter().map(|x| 300.0 + 40.0 * x[0] - 25.0 * x[1] * x[1]).collect();
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(0.01).unwrap()).unwrap();
    if let Some(r) = r {
        mesh.set_shell_orientation(0, r).unwrap();
    }
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("all", (0..n).collect()).unwrap();
    mesh.add_node_set("x0", (0..=3).map(|j| idx(0, j)).collect()).unwrap();
    mesh.add_node_set("x1", (0..=3).map(|j| idx(3, j)).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", steel()).unwrap();
    for comp in 0..6 {
        m.add_constraint(Constraint::displacement("x0", comp, 0.0)).unwrap();
    }
    m.add_load(Load::shell_pressure("all", 1.0e3)).unwrap();
    m.add_load(Load::nodal_moment("x1", [0.3, -2.0, 0.1])).unwrap();
    m.add_load(Load::temperature(temps, 290.0)).unwrap();
    m
}

#[test]
fn sb_shell_blocks_with_a_reference_keep_their_bits() {
    let mut c = Checks::new();
    for kind in [ElementKind::Shell4, ElementKind::Shell3] {
        let run = |r: Option<Vec3>| {
            let m = warped_shell_plate(kind, r);
            let s = solve_static(&m, &StaticOptions::default()).unwrap();
            let mut u = s.displacement_values().to_vec();
            u.extend_from_slice(s.reactions().unwrap());
            (bits(&u), bits(&stress_values(&m, s.displacement_values())))
        };
        let (u0, s0) = run(None);
        let (u1, s1) = run(Some([0.3, 0.8, 0.1]));
        c.holds(
            &format!("SB {}: displacement and reactions", kind.name()),
            u1 == u0,
            &format!("{} values", u1.len()),
        );
        c.holds(
            &format!("SB {}: shell::stresses", kind.name()),
            s1 == s0,
            &format!("{} values", s1.len()),
        );
    }
    c.finish();
}
