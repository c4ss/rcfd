//! `[mesh.reshape]` of a solid case (F-1573, ADR 1757): the table and its checks are those of [`crate::mesh_reshape`]; here
//! are the surfaces, what holds a node (D4) and the cells (D6) of a solid mesh.

use super::growth::shape::{cell, edges_and_middles, LEFT_OF_CELL};
use super::{diag, sorted_names, str_at, SolidCase};
use crate::case::Diagnostic;
use crate::mesh_reshape::{flat_normal, path, schema, Refusal, Table, TABLE};
use rcfd_core::settings::Schema;
use rcfd_core::vec3::{add, axpy, scale, Vec3};
use rcfd_fem::mesh::FaceRef;
use rcfd_fem::SolidMesh;
use rcfd_mesh::morph::{settle, Cells, Spoiled};
use rcfd_mesh::reshape::Hold;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

/// The table within `[mesh]`, for a schema of its own.
pub(super) fn table_schema() -> Schema {
    Schema::object()
        .doc("The shape of the mesh")
        .field("mesh", Schema::object().doc("The mesh").field("reshape", schema()))
}

/// The case without `[mesh.reshape]`, and the table; both `None` without it.
pub(super) fn split(raw: &Value) -> (Option<Value>, Option<Value>) {
    let Some(v) = raw.get("mesh").and_then(|m| m.get("reshape")) else {
        return (None, None);
    };
    let mut main = raw.clone();
    if let Some(m) = main["mesh"].as_object_mut() {
        m.remove("reshape");
    }
    (Some(main), Some(json!({"mesh": {"reshape": v}})))
}

/// The elements of a solid mesh as [`settle`] sees them.
struct SolidCells<'a> {
    mesh: &'a SolidMesh,
    /// The first `cell` of every element.
    first: Vec<f64>,
    middles: Vec<[usize; 3]>,
    hold: &'a [Hold],
    /// Nodes whose moves are given.
    given: BTreeSet<usize>,
}

impl Cells for SolidCells<'_> {
    fn points_of(&self, e: usize) -> Vec<usize> {
        let corners = self.mesh.element_kind(e).corners();
        self.mesh.element_nodes(e)[..corners].to_vec()
    }

    fn spoiled(&self, points: &[Vec3]) -> Vec<Spoiled> {
        let Ok(now) = self.mesh.with_nodes(points.to_vec()) else {
            return Vec::new();
        };
        let one = |e: usize| {
            let left = cell(&now, e) / self.first[e];
            if left > LEFT_OF_CELL {
                return None;
            }
            let nodes = self.mesh.element_nodes(e);
            let mut place = [0.0; 3];
            for &n in nodes {
                axpy(&mut place, 1.0 / nodes.len() as f64, self.mesh.nodes()[n]);
            }
            let why = if left <= 0.0 {
                "it is turned over".into()
            } else {
                format!("it is bent until {left:.3} of its first shape is left, below {LEFT_OF_CELL}")
            };
            Some(Spoiled { cell: e, place, why })
        };
        (0..now.n_elements()).filter_map(one).collect()
    }

    fn complete(&self, moves: &mut [Vec3]) {
        for &[m, a, b] in self.middles.iter().filter(|m| !self.given.contains(&m[0])) {
            moves[m] = self.hold[m].through(scale(add(moves[a], moves[b]), 0.5));
        }
    }
}

impl SolidCase {
    /// The refusals of the table that need no mesh (D12).
    pub(super) fn reshape_errors(&self) -> Vec<Diagnostic> {
        let Some(v) = &self.reshape else {
            return Vec::new();
        };
        let mut out = self.reshape_refused(Table::read(v).err().unwrap_or_default());
        if self.bodies.is_some() {
            let m = "is not available with [bodies], [ties] or [contacts]: each body has its own mesh";
            out.push(diag(&self.text, TABLE, m.to_string()));
        }
        out
    }

    fn reshape_refused(&self, list: Vec<Refusal>) -> Vec<Diagnostic> {
        list.into_iter().map(|(k, m)| diag(&self.text, &path(&k), m)).collect()
    }

    /// The mesh with the shape of the numbers (D4 to D11); the mesh itself without the table or with all numbers 0.
    pub(super) fn reshaped(&self, mesh: SolidMesh) -> Result<SolidMesh, Vec<Diagnostic>> {
        let Some(v) = &self.reshape else {
            return Ok(mesh);
        };
        let one = |r: Refusal| self.reshape_refused(vec![r]);
        let table = Table::read(v).map_err(|r| self.reshape_refused(r))?;
        let (faces, slides) = solid_surfaces(&mesh, &table).map_err(one)?;
        if table.is_zero() {
            return Ok(mesh);
        }
        let (hold, stays) = self.reshape_holds(&mesh, &faces, &slides);
        let nodes: BTreeSet<usize> = faces.iter().flat_map(|f| mesh.face_nodes(*f)).collect();
        let list: Vec<usize> = nodes.iter().copied().collect();
        let name = |n: usize| stays.get(&n).cloned().unwrap_or_else(|| "another surface".into());
        let given = table.given(mesh.nodes(), &list, &hold, &name).map_err(one)?;
        let (edges, middles) = edges_and_middles(&mesh);
        let moved = {
            let cells = SolidCells {
                first: (0..mesh.n_elements()).map(|e| cell(&mesh, e)).collect(),
                mesh: &mesh,
                middles,
                hold: &hold,
                given: nodes,
            };
            settle(mesh.nodes(), &edges, &hold, &given, &cells).map_err(|e| one((String::new(), e.to_string())))?
        };
        match moved {
            Ok(new) => mesh
                .with_nodes(new.points)
                .map_err(|e| one((String::new(), e.to_string()))),
            Err(no) => Err(one(("numbers".into(), table.no_room(&no, mesh.nodes(), &list)))),
        }
    }

    /// What every node may do (D4), and for the fixed ones what holds them.
    fn reshape_holds(
        &self,
        mesh: &SolidMesh,
        moving: &BTreeSet<FaceRef>,
        slides: &[(BTreeSet<FaceRef>, Vec3)],
    ) -> (Vec<Hold>, BTreeMap<usize, String>) {
        let mut normals: Vec<Vec<Vec3>> = vec![Vec::new(); mesh.nodes().len()];
        let mut named = moving.clone();
        for (faces, n) in slides {
            let nodes: BTreeSet<usize> = faces.iter().flat_map(|f| mesh.face_nodes(*f)).collect();
            nodes.iter().for_each(|&p| normals[p].push(*n));
            named.extend(faces);
        }
        let mut hold: Vec<Hold> = normals.iter().map(|n| Hold::of(n)).collect();
        // the element sets of the materials tell the parts apart (amendment 1)
        let mut part: Vec<Vec<usize>> = vec![Vec::new(); mesh.n_elements()];
        let mut k = 0;
        for table in ["materials", "orthotropic_materials"] {
            for name in sorted_names(&self.raw[table]) {
                let set = str_at(&self.raw[table][&name], "element_set");
                mesh.element_set(set)
                    .into_iter()
                    .flatten()
                    .for_each(|&e| part[e].push(k));
                k += 1;
            }
        }
        let mut sets: BTreeMap<FaceRef, &str> = BTreeMap::new();
        for s in mesh.surface_set_names() {
            for f in mesh.surface_set(s).into_iter().flatten() {
                sets.entry(*f).or_insert(s);
            }
        }
        let mut stays = BTreeMap::new();
        for at in mesh.face_incidence().values() {
            let between = at.windows(2).any(|w| part[w[0].element] != part[w[1].element]);
            if !(at.len() == 1 || between) || at.iter().any(|f| named.contains(f)) {
                continue;
            }
            let what = || match at.iter().find_map(|f| sets.get(f)) {
                Some(s) => format!("the surface set '{s}'"),
                None if between => "the border of two materials".into(),
                None => "a face in no named surface set".into(),
            };
            for p in mesh.face_nodes(at[0]) {
                hold[p] = Hold::Fixed;
                stays.entry(p).or_insert_with(what);
            }
        }
        (hold, stays)
    }
}

/// The faces that move, and those that slide with their normals.
type Surfaces = (BTreeSet<FaceRef>, Vec<(BTreeSet<FaceRef>, Vec3)>);

fn solid_surfaces(mesh: &SolidMesh, table: &Table) -> Result<Surfaces, Refusal> {
    if !mesh.blocks().iter().all(|b| b.kind().is_solid()) {
        return Err((String::new(), "takes a mesh of volume elements only".into()));
    }
    let faces = |key: &str, name: &String| -> Result<BTreeSet<FaceRef>, Refusal> {
        let Some(list) = mesh.surface_set(name).filter(|l| !l.is_empty()) else {
            let known: Vec<&str> = mesh.surface_set_names().collect();
            let m = format!(
                "surface set '{name}' does not exist (surface sets: {})",
                known.join(", ")
            );
            return Err((key.into(), m));
        };
        Ok(list.iter().copied().collect())
    };
    let mut moving = BTreeSet::new();
    for name in &table.surfaces {
        moving.extend(faces("surfaces", name)?);
    }
    let mut slides = Vec::new();
    for name in &table.slide {
        let own = faces("slide", name)?;
        let areas: Vec<Vec3> = own.iter().map(|f| mesh.face_area_vector(*f)).collect();
        let Some(n) = flat_normal(&areas) else {
            return Err((
                "slide".into(),
                format!("'{name}' is not flat, so its nodes cannot slide on it"),
            ));
        };
        slides.push((own, n));
    }
    Ok((moving, slides))
}
