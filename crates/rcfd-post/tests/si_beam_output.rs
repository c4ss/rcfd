//! F-512 (ADR 0423): beam results in the solid output. Checks A1 to A6 and the negative controls N1 to N3 of the
//! registration (B1 is in `si_beam_output_bytes.rs`, B2 the existing tests). The parser is the one of `sb_solid_output.rs`.

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::hex_box;
use rcfd_fem::{
    BeamSection, BlockProperty, Constraint, DofMap, ElementKind, Load, Material, SolidMesh, SolidModel, SolidResult,
};
use rcfd_post::solid_output::{beam_fields, solid_vtu_string};

// ------------------------------------------------------------------------------------------------------------ the parser

// ----------------------------------------------------------------------------------------------------------- the checks

struct Checks(Vec<String>);

impl Checks {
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

// ---------------------------------------------------------------------------------------------------------- fixture F

const N_NODES: usize = 5;

fn section1() -> BeamSection {
    BeamSection::new(0.012, 3.0e-6, 5.0e-6, 4.0e-6, 0.85, 0.75).unwrap()
}

fn frame_model() -> SolidModel {
    let nodes: Vec<Vec3> = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [1.0, 1.0, 1.0],
        [2.0, 2.0, 2.0],
    ];
    let v = [1.0, 2.0, 3.0];
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Beam2, vec![0, 1, 1, 2]).unwrap();
    mesh.add_block(ElementKind::Beam2, vec![2, 3]).unwrap();
    for b in 0..2 {
        mesh.set_block_property(b, BlockProperty::beam(section1(), v).unwrap())
            .unwrap();
    }
    mesh.add_element_set("all", vec![0, 1, 2]).unwrap();
    mesh.add_node_set("root", vec![0]).unwrap();
    mesh.add_node_set("tip", vec![3]).unwrap();
    mesh.add_node_set("lone", vec![4]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("lone", c, 0.0)).unwrap();
    }
    m.add_load(Load::nodal_force("tip", [1200.0, -2500.0, 3700.0])).unwrap();
    m.add_load(Load::nodal_moment("tip", [450.0, -300.0, 200.0])).unwrap();
    m
}

#[test]
fn n1_n2_n3_refusals() {
    let mut c = Checks(Vec::new());
    // N1: a Tet4 block and a separate Beam2 block.
    let nodes: Vec<Vec3> = vec![
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
    ];
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(ElementKind::Tet4, vec![0, 1, 2, 3]).unwrap();
    mesh.add_block(ElementKind::Beam2, vec![4, 5]).unwrap();
    mesh.set_block_property(1, BlockProperty::beam(section1(), [0.0, 1.0, 0.0]).unwrap())
        .unwrap();
    let mixed = SolidModel::new(mesh);
    let dofs = mixed.dof_map();
    let zeros = vec![0.0; dofs.n_equations()];
    let r = SolidResult::new(dofs, zeros).unwrap();
    let e1 = solid_vtu_string(&mixed, &r).unwrap_err().to_string();
    let e2 = beam_fields(&mixed, &r).unwrap_err().to_string();
    println!("N1: {e1}");
    c.holds(
        "N1 mixed model refused naming Beam2 and ADR 0423",
        e1.contains("Beam2") && e1.contains("ADR 0423") && e2.contains("Beam2") && e2.contains("ADR 0423"),
        &e1,
    );
    // N2: the frame with a result of another numbering.
    let model = frame_model();
    let other = SolidResult::new(DofMap::uniform(N_NODES, 3), vec![0.0; 3 * N_NODES]).unwrap();
    let e = solid_vtu_string(&model, &other).unwrap_err().to_string();
    println!("N2: {e}");
    c.holds(
        "N2 other DofMap refused naming displacement",
        e.contains("displacement") && beam_fields(&model, &other).is_err(),
        &e,
    );
    // N3 (amendment 1): a solid model with a result whose node 0 has six unknowns (and node 1 none, so the count is 3 n).
    let hex = SolidModel::new(hex_box([0.0; 3], [1.0; 3], [1, 1, 1]).unwrap());
    let n = hex.mesh().nodes().len();
    let mut counts = vec![3; n];
    counts[0] = 6;
    counts[1] = 0;
    let six = SolidResult::new(DofMap::from_counts(&counts), vec![0.0; 3 * n]).unwrap();
    let e = solid_vtu_string(&hex, &six).unwrap_err().to_string();
    println!("N3: {e}");
    c.holds(
        "N3 six components on a solid model refused as before",
        e.contains("node 0 has 6 components; the solid output writes 3"),
        &e,
    );
    c.finish();
}

/// N2b (ADR 0423 amendment 2): a result with the model's number of unknowns and another layout.
#[test]
fn n2b_same_count_other_layout_refused() {
    let model = frame_model();
    let other = SolidResult::new(DofMap::from_counts(&[6, 6, 6, 3, 6]), vec![0.0; 27]).unwrap();
    assert_eq!(model.dof_map().n_equations(), 27);
    let e = solid_vtu_string(&model, &other).unwrap_err().to_string();
    println!("N2b: {e}");
    assert!(
        e.contains("displacement") && beam_fields(&model, &other).is_err(),
        "N2b MISSED: {e}"
    );
    println!("N2b: refused naming displacement met");
}
