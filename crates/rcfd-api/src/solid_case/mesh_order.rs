//! F-1651 (ADR 1732): a solid case reads a Gmsh file with the corner nodes of its cells. Where the file has more, the setup,
//! the report and the programs say how many nodes are left out and which key takes them.

use super::{diag, shell_sections, str_at, SolidCase, SolidSetup};
use crate::case::Diagnostic;
use rcfd_io::gmsh_solid::LeftOut;
use serde_json::{Map, Value};

/// How far a mid-edge node may lie from the middle of its edge, over the length of the edge, and still be the node that
/// `mesh.quadratic` makes there (D2): above the rounding of a file in single precision.
const IN_THE_MIDDLE: f64 = 1.0e-6;

impl SolidCase {
    /// The warning for a file read without the nodes `left` (D2, D3); `None` where the calculation has them anyway.
    pub(super) fn nodes_left_out(&self, mesh: &Value, left: &LeftOut) -> Option<Diagnostic> {
        let file = str_at(mesh, "file");
        let LeftOut {
            in_file,
            used,
            cells,
            off_middle,
        } = left;
        let (what, key) = match cells[..] {
            [(11, n)] => (format!("its {n} cells are 10-node tetrahedra"), true),
            [(17, n)] => (format!("its {n} cells are 20-node hexahedra"), true),
            _ => ("not all its cells are linear".to_string(), false),
        };
        let fix = if key {
            "mesh.prisms = true takes the cells of the file as they are, with their curved edges"
        } else {
            "no key takes them: export the mesh with 10-node tetrahedra alone or with 20-node hexahedra alone, and set \
             mesh.prisms = true"
        };
        if mesh["quadratic"].as_bool().unwrap_or(false) {
            if *off_middle <= IN_THE_MIDDLE {
                return None;
            }
            let m = format!(
                "the cells of '{file}' have {in_file} nodes and only the {used} at their corners are used ({what}): \
                 mesh.quadratic = true puts nodes of its own in the middle of straight edges, where those of the file lie up to \
                 {:.2} percent of the edge beside it, so a curved surface is calculated with flat faces. In its place: {fix}",
                100.0 * off_middle
            );
            return Some(diag(&self.text, "mesh.quadratic", m));
        }
        let straight = if matches!(cells[..], [(11, _)]) {
            " (mesh.quadratic = true gives them nodes in the middle of straight edges)"
        } else {
            ""
        };
        let m = format!(
            "the cells of '{file}' have {in_file} nodes and only the {used} at their corners are used ({what}): the \
             calculation has linear cells, which are stiffer and have flat faces. To use the nodes of the file: {fix}{straight}"
        );
        Some(diag(&self.text, "mesh.file", m))
    }
}

impl SolidSetup {
    /// [`SolidSetup::mesh_warnings`] as texts, each with its key first, as the `warnings` of a report have them.
    pub fn mesh_warning_texts(&self) -> Vec<String> {
        let text = |w: &Diagnostic| format!("{}: {}", w.path, w.message);
        self.mesh_warnings.iter().map(text).collect()
    }
}

/// Adds them to the `warnings` of a report; nothing without one.
pub(super) fn add_to_report(report: &mut Map<String, Value>, setup: &SolidSetup) {
    for text in setup.mesh_warning_texts() {
        shell_sections::warn(report, text);
    }
}
