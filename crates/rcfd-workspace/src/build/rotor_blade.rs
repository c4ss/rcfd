//! F-1083 (ADR 1564): the blades of the head of `bladed_rotor_head` as the solid family `bladed_rotor_blade`.
//!
//! The parameters are those of the head. The elements fill the cells the flow mesh leaves out, on its own nodes, so the
//! set `wetted` and the flow mesh's patch `blade` have the same coordinates.

use super::rotor_head::{located, materialised, recipe_of, spec_of};
use super::solid::{native_bytes, SolidBuilt};
use super::Refusal;
use rcfd_fem::{ElementKind, FaceRef, SolidMesh};
use rcfd_mesh::rotor_head::{blades, Blades, HeadSpec};
use serde_json::{Map, Value};
use std::collections::BTreeSet;

const NAME: &str = "bladed_rotor_blade";

pub(super) fn is_family(name: &str) -> bool {
    name == NAME
}

pub(super) fn names() -> impl Iterator<Item = &'static str> {
    std::iter::once(NAME)
}

/// The solid mesh of the blades with its sets (D2, D3).
fn solid_mesh(b: &Blades) -> rcfd_fem::Result<SolidMesh> {
    let [ni, nj, nk] = b.n;
    let (mut conn, mut root, mut wetted, mut tip) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for blade in 0..b.count {
        for k in 0..nk {
            for j in 0..nj {
                for i in 0..ni {
                    let element = conn.len() / 8;
                    // xi is around, eta along z and zeta outward: a right-handed element
                    for (a, c, d) in [
                        (0, 0, 0),
                        (1, 0, 0),
                        (1, 1, 0),
                        (0, 1, 0),
                        (0, 0, 1),
                        (1, 0, 1),
                        (1, 1, 1),
                        (0, 1, 1),
                    ] {
                        conn.push(b.node(blade, [i + c, j + a, k + d]));
                    }
                    if k == 0 {
                        root.push(FaceRef { element, face: 0 });
                    }
                    for (outer, face) in [
                        (k + 1 == nk, 1),
                        (i == 0, 2),
                        (j + 1 == nj, 3),
                        (i + 1 == ni, 4),
                        (j == 0, 5),
                    ] {
                        if outer {
                            wetted.push(FaceRef { element, face });
                        }
                    }
                }
            }
        }
        for j in 0..=nj {
            tip.extend((0..=ni).map(|i| b.node(blade, [i, j, nk])));
        }
    }
    let (n_nodes, n_elements) = (b.nodes.len(), conn.len() / 8);
    let mut m = SolidMesh::new(b.nodes.clone())?;
    m.add_block(ElementKind::Hex8, conn)?;
    m.add_element_set("all", (0..n_elements).collect())?;
    let per_blade = ni * nj * nk;
    for blade in 0..b.count {
        let elements = blade * per_blade..(blade + 1) * per_blade;
        m.add_element_set(&format!("blade_{}", blade + 1), elements.collect())?;
    }
    m.add_node_set("all", (0..n_nodes).collect())?;
    m.add_node_set("tip", tip)?;
    for (name, faces) in [("root", root), ("wetted", wetted)] {
        let nodes: BTreeSet<usize> = faces.iter().flat_map(|f| m.face_nodes(*f)).collect();
        m.add_node_set(name, nodes.into_iter().collect())?;
        m.add_surface_set(name, faces)?;
    }
    Ok(m)
}

/// The mesh of `params` and the specification they give.
fn generate(params: &Map<String, Value>) -> Result<(HeadSpec, SolidMesh), Vec<Refusal>> {
    let spec = spec_of(NAME, params)?;
    let b = blades(&spec).map_err(located)?;
    let mesh = solid_mesh(&b).map_err(|e| vec![("/params".to_string(), e.to_string())])?;
    for e in 0..mesh.n_elements() {
        if !mesh.jacobians_at_nodes(e).iter().all(|j| *j > 0.0) {
            return Err(vec![(
                "/params/twist".to_string(),
                format!("element {e} of the blade is folded: the blade is twisted too much for the cell counts"),
            )]);
        }
    }
    Ok((spec, mesh))
}

pub(super) fn build(params: &Map<String, Value>) -> Result<SolidBuilt, Vec<Refusal>> {
    let (mut spec, mesh) = generate(params)?;
    let params = materialised(&mut spec, params);
    Ok(SolidBuilt {
        family: NAME,
        mesh,
        recipe: recipe_of(NAME, &params),
        params,
    })
}

/// The bytes a recorded recipe rebuilds; `None` when the family is not this one.
pub(super) fn rebuilt(fam: &str, values: &Map<String, Value>, recipe: &Value) -> Result<Option<Vec<u8>>, Vec<Refusal>> {
    if !is_family(fam) {
        return Ok(None);
    }
    let (_, mesh) = generate(values)?;
    native_bytes(&mesh, recipe).map(Some)
}
