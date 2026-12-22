//! F-1247 (ADR 1299): MG004, a shell element set of a solid case whose normals disagree: the edges two of its shells
//! traverse in the same direction, counted by [`rcfd_mesh::surface::diagnose`]. One set per `[shell_sections.<name>]`; free
//! edges and edges with three or more shells are legitimate and not counted (D1, D2).

use super::{diag, locate_line, Input};
use rcfd_fem::mesh::{ElementKind, SolidMesh};
use rcfd_mesh::surface::{diagnose, edge_groups, DiagOptions, TriSurface};
use serde_json::{json, Value};

/// The most edges a diagnostic lists (`misoriented_edges` gives the number).
const MAX_EDGES: usize = 5;

/// MG004 for each section of the file `raw` on the mesh of the built model; a set the mesh does not have was excluded.
pub(super) fn append(raw: &Value, mesh: &SolidMesh, input: &Input, out: &mut Vec<Value>) {
    let Some(sections) = raw["shell_sections"].as_object() else {
        return;
    };
    for (name, section) in sections {
        let set = section["element_set"].as_str().unwrap_or_default();
        let Some(elements) = mesh.element_set(set) else {
            continue;
        };
        let mut tris = Vec::new();
        for &e in elements {
            let n = mesh.element_nodes(e);
            match mesh.element_kind(e) {
                ElementKind::Shell3 => tris.push([n[0], n[1], n[2]]),
                ElementKind::Shell4 => tris.extend([[n[0], n[1], n[2]], [n[0], n[2], n[3]]]),
                _ => {}
            }
        }
        let surface = TriSurface::new(mesh.nodes().to_vec(), tris);
        let count = diagnose(&surface, &DiagOptions::default()).misoriented_edges;
        if count == 0 {
            continue;
        }
        let edges: Vec<(usize, usize)> = edge_groups(&surface.tris)
            .into_iter()
            .filter(|(_, uses)| uses.len() == 2 && uses[0].1 == uses[1].1)
            .map(|(edge, _)| edge)
            .take(MAX_EDGES)
            .collect();
        let (a, b) = edges[0];
        let (p, q) = (surface.points[a], surface.points[b]);
        let [x, y, z] = [0, 1, 2].map(|i| 0.5 * (p[i] + q[i]));
        let layup = section["plies"].as_array().is_some_and(|l| !l.is_empty());
        let meaning = if layup {
            "the order of its plies (bottom first), the sense of their angles and its top and bottom faces"
        } else {
            "its top and bottom faces, with the signs of the moments and of the stresses on them"
        };
        let path = format!("shell_sections.{name}.element_set");
        let mut v = diag(
            "MG004",
            "error",
            "topology",
            &path,
            Some(set.to_string()),
            format!(
                "the normals of the shell element set '{set}' disagree across {count} edges, where the two shells have \
                 opposite node orders; the first is the edge of the nodes {a} and {b} at ({x:.6e}, {y:.6e}, {z:.6e}) m. A \
                 shell's normal decides {meaning}"
            ),
            "reverse the node order of the elements on one side of these edges in the mesh, or give parts whose opposite \
             normals are meant a set and a section of their own"
                .into(),
        );
        v["misoriented_edges"] = json!(count);
        v["edges"] = json!(edges);
        if let Some(l) = locate_line(input.text, &path) {
            v["line"] = json!(l);
        }
        out.push(v);
    }
}
